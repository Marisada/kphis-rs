use axum::{extract::Query, Json};

use kphis_api_core::{open_api::{DocOne, DocVec, DocVecU32}, state::RequestState};
use kphis_api_query::user::note;
use kphis_model::{
    fetch::ExecuteResponse,
    user::note::{UserNote, UserNoteSave, UserNoteParams},
};
use kphis_util::error::AppError;

/// /api/user-note
///
/// Get UserNote by PARAMS, return list of UserNote
#[utoipa::path(
    get,
    path = "/user-note",
    responses(DocVec<UserNote>),
    params(UserNoteParams),
)]
pub async fn get_user_note(Query(params): Query<UserNoteParams>, ctx: RequestState) -> Result<Json<Vec<UserNote>>, AppError> {
    ctx.authorize(false).await?;

    let response = note::get_user_note(&params, &ctx.user_state.user.loginname, &ctx.api_state.db_pool, &ctx.api_state.kphis_extra()).await?;

    Ok(Json(response))
}

/// /api/user-note
///
/// Tries to create/edit UserNote
#[utoipa::path(
    post,
    path = "/user-note",
    request_body = UserNoteSave,
    responses(DocVecU32<ExecuteResponse>),
)]
pub async fn post_user_note(ctx: RequestState, Json(payload): Json<UserNoteSave>) ->  Result<Json<(u32, Vec<ExecuteResponse>)>, AppError> {
    ctx.authorize(false).await?;

    // let response = config::insert_dup_user_config(&payload, &ctx.user_state.user.loginname, &ctx.api_state.db_pool, &ctx.api_state.kphis_extra()).await?;
    // TODO
    let response = (0, vec![ExecuteResponse::default()]);

    Ok(Json(response))
}

/// /api/user-config
///
/// Tries to delete UserNote
#[utoipa::path(
    patch,
    path = "/user-note",
    responses(DocOne<ExecuteResponse>),
    params(UserNoteParams),
)]
pub async fn delete_user_note(Query(params): Query<UserNoteParams>, ctx: RequestState) -> Result<Json<ExecuteResponse>, AppError> {
    ctx.authorize(false).await?;

    if let Some(user_note_id) = params.user_note_id {
        let response = note::delete_user_note(user_note_id, &ctx.user_state.user.loginname, &ctx.api_state.db_pool, &ctx.api_state.kphis_extra()).await?;

        Ok(Json(response))
    } else {
        Err(AppError::app_400("Delete UserNote"))
    }
}
