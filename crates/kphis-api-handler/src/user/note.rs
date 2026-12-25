use axum::{extract::Query, Json};

use kphis_api_core::{open_api::{DocOne, DocVec, DocVecU32}, state::RequestState};
// use kphis_api_query::user::note;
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

    // let response = consult::get_ipd_consult_list(params, ctx.api_state.hosxp_hn_len(), ctx.api_state.hosxp_an_len(), &ctx.api_state.db_pool, &ctx.api_state.hosxp(), &ctx.api_state.kphis()).await?;
    // TODO
    let response = Vec::new();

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

    // let response = match payload {
    //     UserConfigCommand::Clear2fa(target_loginname) => config::remove_totp(&target_loginname, &ctx.user_state.user.loginname, &ctx.api_state.db_pool, &ctx.api_state.kphis_extra()).await?,
    //     UserConfigCommand::ClearFailed(target_loginname) => config::clear_failed(&target_loginname, &ctx.user_state.user.loginname, &ctx.api_state.db_pool, &ctx.api_state.kphis_extra()).await?,
    // };
    // TODO
    let response = ExecuteResponse::default();

    Ok(Json(response))
}
