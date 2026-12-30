use std::collections::HashSet;

use kphis_model::user::note::UserNoteParams;

use crate::{TABLE_CREATE_COLUMNS, TABLE_CREATE_PREPARED, TABLE_UPDATE_SET};

// SELECT n.user_note_id,n.user_note_detail,shared,GROUP_CONCAT(CONCAT(t.user_note_tag_id,'^',t.user_note_tag) SEPARATOR '|') AS tags
// FROM kphis_extra.user_note n
//   LEFT JOIN kphis_extra.user_note_tag_list nt ON nt.user_note_id=n.user_note_id
//   LEFT JOIN kphis_extra.user_note_tag t ON t.user_note_tag_id=nt.user_note_tag_id
// WHERE (n.loginname=? OR n.shared='Y') AND nt.user_note_tag_id IN (?)  
// GROUP BY n.user_note_id;
/// user_note_tag_id
pub fn select_user_note(params: &UserNoteParams, kphis_extra: &str) -> String {
    let tag_ids = params.tag_ids.as_ref().map(|ids_s| {
        let ids = ids_s.split(',').filter_map(|s| s.trim().parse::<u32>().ok()).map(|u| u.to_string()).collect::<Vec<String>>();
        if ids.is_empty() {
            String::new()
        } else {
            [" AND nt.user_note_tag_id IN (",&ids.join(","),")"].concat()
        }
    }).unwrap_or_default();
    let shared = params.shared.as_ref().and_then(|s| (s == "Y").then(|| " OR n.shared='Y'")).unwrap_or_default();
    [
        "SELECT n.user_note_id,n.user_note_detail,shared,GROUP_CONCAT(CONCAT(t.user_note_tag_id,'^',t.user_note_tag) SEPARATOR '|') AS tags \
        FROM ",kphis_extra,".user_note n \
            LEFT JOIN ",kphis_extra,".user_note_tag_list nt ON nt.user_note_id=n.user_note_id \
            LEFT JOIN ",kphis_extra,".user_note_tag t ON t.user_note_tag_id=nt.user_note_tag_id \
        WHERE (n.loginname=?",shared,")",&tag_ids,
        " GROUP BY n.user_note_id;"
    ].concat()
}

// INSERT INTO kphis_extra.user_note (user_note_detail,loginname,shared,create_user,create_datetime,update_user,update_datetime,version) VALUES
//   (?,?,?,?,NOW(),?,NOW(),1);
/// user_note_detail, loginname, shared, loginname, loginname
pub fn insert_user_note(kphis_extra: &str) -> String {
    ["INSERT INTO ",kphis_extra,".user_note (user_note_detail,loginname,shared",TABLE_CREATE_COLUMNS,") VALUES (?,?,?",TABLE_CREATE_PREPARED,");"].concat()
}

// UPDATE kphis_extra.user_note SET user_note_detail=?,shared=?,update_user=?,update_datetime=NOW(),version=(version+1) WHERE user_note_id=?;
/// user_note_detail, shared, loginname, user_note_id
pub fn update_user_note(kphis_extra: &str) -> String {
    ["UPDATE ",kphis_extra,".user_note SET user_note_detail=?,shared=?",TABLE_UPDATE_SET," WHERE user_note_id=?;"].concat()
}

// SELECT user_note_tag_id FROM kphis_extra.user_note_tag WHERE user_note_tag=?;
/// user_note_tag
pub fn select_user_note_tag_id(kphis_extra: &str) -> String {
    ["SELECT user_note_tag_id FROM ",kphis_extra,".user_note_tag WHERE user_note_tag=?;"].concat()
}

// INSERT INTO kphis_extra.user_note_tag (user_note_tag,create_user,create_datetime,update_user,update_datetime,version) VALUES (?,?,NOW(),?,NOW(),1);
/// user_note_tag, loginname, loginname
pub fn insert_user_note_tag(kphis_extra: &str) -> String {
    ["INSERT INTO ",kphis_extra,".user_note_tag (user_note_tag",TABLE_CREATE_COLUMNS,") VALUES (?",TABLE_CREATE_PREPARED,");"].concat()
}

// INSERT INTO kphis_extra.user_note_tag_list (user_note_tag_id,user_note_note_id,create_user,create_datetime,update_user,update_datetime,version) VALUES
//     (?,?,?,NOW(),?,NOW(),1);
pub fn insert_user_note_tag_list(user_note_tag_ids: &HashSet<u32>, user_note_id: u32, loginname: &str, kphis_extra: &str) -> String {
    let values = user_note_tag_ids.iter().map(|user_note_tag_id| {
        ["(",&user_note_tag_id.to_string(),",",&user_note_id.to_string(),",'",loginname,"',NOW(),'",loginname,"',NOW(),1)"].concat()
    }).collect::<Vec<String>>().join(",");

    ["INSERT INTO ",kphis_extra,".user_note_tag_list (user_note_tag_id,user_note_id",TABLE_CREATE_COLUMNS,") VALUES ",&values,";"].concat()
}

// DELETE FROM kphis_extra.user_note_tag_list WHERE user_note_id=?;
/// user_note_id
pub fn delete_user_note_list(kphis_extra: &str) -> String {
    ["DELETE FROM ",kphis_extra,".user_note_tag_list WHERE user_note_id=?;"].concat()
}

// DELETE kphis_extra.user_note, kphis_extra.user_note_tag_list FROM kphis_extra.user_note
//   LEFT JOIN kphis_extra.user_note_tag_list ON user_note_tag_list.user_note_id=user_note.user_note_id
// WHERE user_note.user_note_id=? AND user_note.loginname=?;
/// user_note_id, loginname
pub fn delete_user_note(kphis_extra: &str) -> String {
    [
        "DELETE ",kphis_extra,".user_note, ",kphis_extra,".user_note_tag_list FROM ",kphis_extra,".user_note \
            LEFT JOIN ",kphis_extra,".user_note_tag_list ON user_note_tag_list.user_note_id=user_note.user_note_id \
        WHERE user_note.user_note_id=? AND user_note.loginname=?;"
    ].concat()
}