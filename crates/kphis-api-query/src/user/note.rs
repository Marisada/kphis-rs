use std::collections::HashSet;

use sqlx::{AssertSqlSafe, MySql, Pool, Row, mysql::{MySqlRow, MySqlQueryResult}};

use kphis_model::{
    fetch::ExecuteResponse,
    user::note::{UserNote, UserNoteParams, UserNoteSave, UserNoteTag},
};
use kphis_sql::user::note;
use kphis_util::{error::{AppError, Source}, util::{str_some, explode_cap_pipe_iter}};

pub async fn get_user_note(params: &UserNoteParams, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<Vec<UserNote>, AppError> {
    let sql = note::select_user_note(params, kphis_extra);
    sqlx::query(AssertSqlSafe(sql))
        .bind(loginname)
        .fetch_all(pool)
        .await
        .map_err(|e| Source::SQLx.to_error(500, e, "Select UserNote"))?
        .iter()
        .map(user_note_from_row)
        .collect::<sqlx::Result<Vec<UserNote>>>()
        .map_err(|e| Source::SQLx.to_error(500, e, "Select UserNote"))
}
fn user_note_from_row(row: &MySqlRow) -> sqlx::Result<UserNote> {
    let tags_concat_opt: Option<String> = row.try_get("tags")?;
    let tags = tags_concat_opt.map(|tags_concat| explode_cap_pipe_iter(&tags_concat, 2).filter_map(|tuple| {
        if tuple.len() == 2 {
            tuple[0].parse::<u32>().ok().map(|user_note_tag_id| {
                UserNoteTag {
                    user_note_tag_id,
                    user_note_tag: tuple[1].to_owned(),
                }
            })
        } else {
            None
        }
    }).collect::<Vec<UserNoteTag>>()).unwrap_or_default();

    Ok(UserNote {
        user_note_id: row.try_get("user_note_id")?,
        user_note_detail: row.try_get("user_note_detail")?,
        shared: row.try_get("shared")?,
        tags,
    })
}

pub async fn post_focus_note(save: &UserNoteSave, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<(u32, Vec<ExecuteResponse>), AppError> {
    if let Some(user_note_id) = save.user_note_id {
        let results = update_user_note_bundle(user_note_id, save, loginname, pool, kphis_extra).await?;

        Ok((user_note_id, results))
    } else {
        insert_user_note_bundle(save, loginname, pool, kphis_extra).await
    }
}

pub async fn insert_user_note_bundle(save: &UserNoteSave, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<(u32, Vec<ExecuteResponse>), AppError> {
    let mut results = Vec::new();
    // 1. Insert user_note
    let insert_user_note_result = insert_user_note(save, loginname, pool, kphis_extra).await?;
    let user_note_id = insert_user_note_result.last_insert_id() as u32;
    results.push(ExecuteResponse::from_query_result(insert_user_note_result, "Insert UserNote"));

    if let Some(concat) = save.tags.as_ref() {
        // prepare tags
        let tags = concat.split("|").filter_map(|s | str_some(s)).collect::<HashSet<String>>();
        let mut tag_ids = HashSet::new();
        // insert tag if not exists, collect user_note_tag_id
        for tag in tags.iter() {
            match get_user_note_tag_id(tag, pool, kphis_extra).await? {
                Some(tag_id) => {
                    tag_ids.insert(tag_id);
                }
                None => {
                    let insert_tag_result = insert_user_note_tag(tag, loginname, pool, kphis_extra).await?;
                    if insert_tag_result.rows_affected() > 0 {
                        tag_ids.insert(insert_tag_result.last_insert_id() as u32);
                    }
                    results.push(ExecuteResponse::from_query_result(insert_tag_result, "Insert UserNoteTag"));
                }
            }
        }
        // insert user_note_tag_list
        if !tag_ids.is_empty() {
            let insert_user_note_tag_list_result = insert_user_note_tag_list(&tag_ids, user_note_id, loginname, pool, kphis_extra).await?;
            results.push(ExecuteResponse::from_query_result(insert_user_note_tag_list_result, "Insert UserNoteTagList"));
        }
    }

    Ok((user_note_id, results))
}

// UPDATE note SET note_detail=? WHERE note_id=?;
//   tags = save.tags.split('|')
//   [
//     SELECT tag_id FROM tag WHERE tag=?; => Some(tag_id) / None
//     None => INSERT INTO tag (tag) VALUES(?); => tag_id as last_insert_id()
//   ]
// DELETE FROM note_tag WHERE note_id=?;
// INSERT INTO note_tag (tag_id, note_id) VALUES (?,?),(?,?);

pub async fn update_user_note_bundle(user_note_id: u32, save: &UserNoteSave, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<(u32, Vec<ExecuteResponse>), AppError> {
    let mut results = Vec::new();
    // 1. Update user_note
    let update_user_note_result = update_user_note(save, loginname, pool, kphis_extra).await?;
    let user_note_id = insert_user_note_result.last_insert_id() as u32;
    results.push(ExecuteResponse::from_query_result(insert_user_note_result, "Insert UserNote"));

    if let Some(concat) = save.tags.as_ref() {
        // prepare tags
        let tags = concat.split("|").filter_map(|s | str_some(s)).collect::<HashSet<String>>();
        let mut tag_ids = HashSet::new();
        // insert tag if not exists, collect user_note_tag_id
        for tag in tags.iter() {
            match get_user_note_tag_id(tag, pool, kphis_extra).await? {
                Some(tag_id) => {
                    tag_ids.insert(tag_id);
                }
                None => {
                    let insert_tag_result = insert_user_note_tag(tag, loginname, pool, kphis_extra).await?;
                    if insert_tag_result.rows_affected() > 0 {
                        tag_ids.insert(insert_tag_result.last_insert_id() as u32);
                    }
                    results.push(ExecuteResponse::from_query_result(insert_tag_result, "Insert UserNoteTag"));
                }
            }
        }
        // insert user_note_tag_list
        if !tag_ids.is_empty() {
            let insert_user_note_tag_list_result = insert_user_note_tag_list(&tag_ids, user_note_id, loginname, pool, kphis_extra).await?;
            results.push(ExecuteResponse::from_query_result(insert_user_note_tag_list_result, "Insert UserNoteTagList"));
        }
    }

    Ok((user_note_id, results))
}

async fn get_user_note_tag_id(tag: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<Option<u32>, AppError> {
    let sql = note::select_user_note_tag_id(kphis_extra);
    sqlx::query(AssertSqlSafe(sql))
        .bind(tag)
        .fetch_optional(pool)
        .await
        .map_err(|e| Source::SQLx.to_error(500, e, "Select UserNoteTag"))?
        .map(|row| row.try_get::<u32, usize>(0))
        .transpose()
        .map_err(|e| Source::SQLx.to_error(500, e, "Select UserNoteTag"))
}

async fn insert_user_note(save: &UserNoteSave, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<MySqlQueryResult, AppError> {
    let insert_user_note_sql = note::insert_user_note(kphis_extra);
    sqlx::query(AssertSqlSafe(insert_user_note_sql))
        .bind(&save.user_note_detail)
        .bind(loginname)
        .bind(&save.shared)
        .bind(loginname)
        .bind(loginname)
        .execute(pool)
        .await
        .map_err(|e| Source::SQLx.to_error(500, e, "Insert UserNote"))
}

async fn insert_user_note_tag(tag: &str, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<MySqlQueryResult, AppError> {
    let sql = note::insert_user_note_tag(kphis_extra);
    sqlx::query(AssertSqlSafe(sql))
        .bind(tag)
        .bind(loginname)
        .bind(loginname)
        .execute(pool)
        .await
        .map_err(|e| Source::SQLx.to_error(500, e, "Insert UserNoteTag"))
}

async fn insert_user_note_tag_list(tag_ids: &HashSet<u32>, user_note_id: u32, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<MySqlQueryResult, AppError> {
    let sql = note::insert_user_note_tag_list(tag_ids, user_note_id, loginname, kphis_extra);
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .map_err(|e| Source::SQLx.to_error(500, e, "Insert UserNoteTagList"))
}

async fn update_user_note(user_note_id: u32, save: &UserNoteSave, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<MySqlQueryResult, AppError> {
    let update_user_note_sql = note::update_user_note(kphis_extra);
    sqlx::query(AssertSqlSafe(insert_user_note_sql))
        .bind(&save.user_note_detail)
        .bind(loginname)
        .bind(&save.shared)
        .bind(loginname)
        .bind(loginname)
        .execute(pool)
        .await
        .map_err(|e| Source::SQLx.to_error(500, e, "Insert UserNote"))
}

pub async fn delete_user_note(user_note_id: u32, loginname: &str, pool: &Pool<MySql>, kphis_extra: &str) -> Result<ExecuteResponse, AppError> {
    let sql = note::delete_user_note(kphis_extra);
    sqlx::query(AssertSqlSafe(sql))
        .bind(user_note_id)
        .bind(loginname)
        .execute(pool)
        .await
        .map(|result| ExecuteResponse::from_query_result(result, "Delete UserNote"))
        .map_err(|e| Source::SQLx.to_error(500, e, "Delete UserNote"))
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {

    use super::*;
    use kphis_sqlx_tester::MySqlTester;

    #[tokio::test]
    #[ignore]
    async fn sqlx_get_user_note() {
        let tester = MySqlTester::new_kphis_extra().await;
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note_tag.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note_tag_list.sql")).execute(&tester.db_pool).await.unwrap();

        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/insert/kphis_extra/user_note.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/insert/kphis_extra/user_note_tag.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/insert/kphis_extra/user_note_tag_list.sql")).execute(&tester.db_pool).await.unwrap();

        // user without shared
        let default = get_user_note(&UserNoteParams::default(),"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(default.len(), 3);
        let found_with_share = get_user_note(&UserNoteParams {shared: Some(String::from("Y")), ..Default::default()},"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found_with_share.len(), 4);
        let found_with_ids = get_user_note(&UserNoteParams {tag_ids: Some(String::from("1,2")), ..Default::default()},"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found_with_ids.len(), 2);
        let found_with_malformed_ids = get_user_note(&UserNoteParams {tag_ids: Some(String::from("x,2")), ..Default::default()},"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found_with_malformed_ids.len(), 1);
        // user_note_id 1 and 4
        let found_with_ids_with_shared = get_user_note(&UserNoteParams {shared: Some(String::from("Y")), tag_ids: Some(String::from("2")), ..Default::default()},"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found_with_ids_with_shared.len(), 2);
        let not_found = get_user_note(&UserNoteParams::default(),"unknown",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert!(not_found.is_empty());
    }

    #[tokio::test]
    #[ignore]
    async fn sqlx_get_user_note_tag_id() {
        let tester = MySqlTester::new_kphis_extra().await;
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note_tag.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/insert/kphis_extra/user_note_tag.sql")).execute(&tester.db_pool).await.unwrap();

        // user without shared
        let found = get_user_note_tag_id("TAG 2",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found, Some(2));
        let not_found = get_user_note_tag_id("unknown",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert!(not_found.is_none());
    }

    #[tokio::test]
    #[ignore]
    async fn sqlx_insert_user_note() {
        let tester = MySqlTester::new_kphis_extra().await;
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note.sql")).execute(&tester.db_pool).await.unwrap();

        let success = insert_user_note(&UserNoteSave::demo(),"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(success.rows_affected(), 1);
        let again_success = insert_user_note(&UserNoteSave::demo(),"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(again_success.rows_affected(), 1);
    }

    #[tokio::test]
    #[ignore]
    async fn sqlx_insert_user_note_tag() {
        let tester = MySqlTester::new_kphis_extra().await;
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note_tag.sql")).execute(&tester.db_pool).await.unwrap();

        let success = insert_user_note_tag("TAG","user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(success.rows_affected(), 1);
        let again_error = insert_user_note_tag("TAG","user",&tester.db_pool,&tester.kphis_extra).await;
        assert!(again_error.is_err());
    }

    #[tokio::test]
    #[ignore]
    async fn sqlx_insert_user_note_tag_list() {
        let tester = MySqlTester::new_kphis_extra().await;
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note_tag_list.sql")).execute(&tester.db_pool).await.unwrap();

        let success = insert_user_note_tag_list(&HashSet::from_iter([1,2]), 1,"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(success.rows_affected(), 2);
        let duplicate_error = insert_user_note_tag_list(&HashSet::from_iter([2]), 1,"user",&tester.db_pool,&tester.kphis_extra).await;
        assert!(duplicate_error.is_err());
    }

    #[tokio::test]
    #[ignore]
    async fn sqlx_delete_user_note() {
        let tester = MySqlTester::new_kphis_extra().await;
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/create/kphis_extra/user_note_tag_list.sql")).execute(&tester.db_pool).await.unwrap();

        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/insert/kphis_extra/user_note.sql")).execute(&tester.db_pool).await.unwrap();
        sqlx::query(include_str!("../../../kphis-sqlx-tester/test_sqls/insert/kphis_extra/user_note_tag_list.sql")).execute(&tester.db_pool).await.unwrap();

        let found_with_list = delete_user_note(1,"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found_with_list.rows_affected, 3); // 1 + 2
        let found_without_list = delete_user_note(3,"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(found_without_list.rows_affected, 1); // 1 + 0
        let not_found = delete_user_note(9,"user",&tester.db_pool,&tester.kphis_extra).await.unwrap();
        assert_eq!(not_found.rows_affected, 0);
    }
}
