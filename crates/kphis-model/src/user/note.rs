use derive_demo::Demo;
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use utoipa::{IntoParams, ToSchema};

use kphis_util::error::{AppError, Source};

use crate::{
    app::AppState,
    endpoint::{EndPoint, QueryString, find_qs},
    fetch::{ExecuteResponse, execute_fetch, execute_fetch_vec_with_u32, fetch_json_api},
};

#[derive(Clone, Default, Deserialize, IntoParams)]
pub struct UserNoteParams {
    /// for delete only
    pub user_note_id: Option<u32>,
    /// comma separated
    pub tag_ids: Option<String>,
    /// 'Y', 'N'
    pub shared: Option<String>,
}

impl QueryString for UserNoteParams {
    fn from_tuples(params: &[(String, String)]) -> Option<Self> {
        (!params.is_empty()).then(|| Self {
            user_note_id: find_qs(params, "user_note_id").and_then(|s| s.parse::<u32>().ok()),
            tag_ids: find_qs(params, "tag_ids"),
            shared: find_qs(params, "shared"),
        })
    }

    fn query_string(&self) -> String {
        let mut queries = Vec::with_capacity(2);
        if let Some(user_note_id) = &self.user_note_id {
            queries.push(["user_note_id=", &user_note_id.to_string()].concat());
        }
        if let Some(tag_ids) = &self.tag_ids {
            queries.push(["tag_ids=", tag_ids].concat());
        }
        if let Some(shared) = &self.shared {
            queries.push(["shared=", shared].concat());
        }

        (!queries.is_empty()).then(|| ["?", &queries.join("&")].concat()).unwrap_or_default()
    }
}

/// User Note
#[derive(Debug, Demo, Serialize, Deserialize, ToSchema)]
#[schema(example = json!(UserNote::demo()))]
pub struct UserNote {
    #[Demo(value = "1")]
    pub user_note_id: u32,
    #[Demo(value = r#"Some(String::from("Note Detail"))"#)]
    pub user_note_detail: Option<String>,
    #[Demo(value = r#"Some(String::from("Y"))"#)]
    pub shared: Option<String>,
    #[Demo(value = r#"vec![UserNoteTag::demo()]"#)]
    pub tags: Vec<UserNoteTag>,
}

impl UserNote {
    /// GET `EndPoint::UserNote`
    pub async fn call_api_get(params: &UserNoteParams, app: Rc<AppState>) -> Result<Vec<Self>, AppError> {
        match fetch_json_api(&[EndPoint::UserNote.base(), params.query_string()].concat(), "GET", None, app).await {
            Ok((response, true)) => {
                let response: Vec<Self> = serde_wasm_bindgen::from_value(response).map_err(|e| Source::SerdeWasm.to_teapot_error(e, "Fetch UserNote"))?;
                Ok(response)
            }
            Ok((app_error, false)) => {
                let error: AppError = serde_wasm_bindgen::from_value(app_error).map_err(|e| Source::SerdeWasm.to_teapot_error(e, "Fetch UserNote"))?;
                Err(error)
            }
            Err(e) => Err(AppError::new_from_js(e, "Fetch Json")),
        }
    }
}

#[derive(Debug, Demo, Serialize, Deserialize, ToSchema)]
#[schema(example = json!(UserNoteTag::demo()))]
pub struct UserNoteTag {
    #[Demo(value = "1")]
    pub user_note_tag_id: u32,
    #[Demo(value = r#"String::from("Tag")"#)]
    pub user_note_tag: String,
}

#[derive(Debug, Demo, Serialize, Deserialize, ToSchema)]
#[schema(example = json!(UserNoteSave::demo()))]
pub struct UserNoteSave {
    #[Demo(value = "Some(1)")]
    pub user_note_id: Option<u32>,
    #[Demo(value = r#"Some(String::from("Note Detail"))"#)]
    pub user_note_detail: Option<String>,
    #[Demo(value = r#"Some(String::from("Y"))"#)]
    pub shared: Option<String>,
    /// separate by '|'
    #[Demo(value = r#"Some(String::from("tag1|tag2"))"#)]
    pub tags: Option<String>,
}

impl UserNoteSave {
    /// POST `EndPoint::UserNote`
    pub async fn call_api_post(&self, app: Rc<AppState>) -> Result<(u32, Vec<ExecuteResponse>), AppError> {
        let body_json = serde_json::to_string(self).map_err(|e| Source::SerdeJson.to_teapot_error(e, "Send UserNoteSave"))?;

        let body = serde_wasm_bindgen::to_value(&body_json).map_err(|e| Source::SerdeWasm.to_teapot_error(e, "Send UserNoteSave"))?;

        execute_fetch_vec_with_u32(&EndPoint::IpdConsult.base(), "POST", Some(&body), app).await
    }

    /// DELETE `EndPoint::UserNote`
    pub async fn call_api_delete(params: &UserNoteParams, app: Rc<AppState>) -> Result<ExecuteResponse, AppError> {
        execute_fetch(&[EndPoint::UserNote.base(), params.query_string()].concat(), "DELETE", None, app).await
    }
}
