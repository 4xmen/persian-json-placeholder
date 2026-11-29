// use std::vec;
use crate::helper::general::ApiRosponse;
use crate::models::Todo;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum_params::Params;
use macros::CheckMate;
use rustavel_core::config::database::{DbPoolType, PKeyType};
use rustavel_core::helper::datetime::now_primitive;
use rustavel_core::helper::number::random;
use rustavel_core::localization::numbers::apply_normalize_to_string;
use serde::Deserialize;

pub async fn index(State(pool): State<DbPoolType>) -> Result<impl IntoResponse, StatusCode> {
    let sql = r#"
        SELECT * FROM todos
        WHERE deleted_at IS NULL
    "#;

    let todos = sqlx::query_as::<_, Todo>(sql)
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            println!("{:#?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(todos))
}

#[derive(CheckMate, Deserialize, Debug)]
pub struct TodoCreateRequest {
    #[validating("required", "min:3", "max:255")]
    title: String,
    done: bool,
}

pub async fn create(Params(todo_request, _): Params<TodoCreateRequest>) -> impl IntoResponse {
    match todo_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("Todo inserted fake successfull".to_string()),
                error: None,
                data: Some(Todo {
                    id: random(11, 1000) as PKeyType,
                    title: todo_request.title,
                    done: todo_request.done,
                    created_at: Some(now_primitive()),
                    updated_at: Some(now_primitive()),
                    deleted_at: None,
                }),
            }),
        ),
        Err(e) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ApiRosponse {
                success: false,
                message: None,
                error: Some(serde_json::to_value(&e.errors).unwrap_or(serde_json::Value::Null)),
                data: None,
            }),
        ),
    }
}

#[derive(CheckMate, Debug, Deserialize)]
pub struct TodoUpdateRequest {
    #[serde(deserialize_with = "apply_normalize_to_string")]
    #[validating("required|exists:todos,id")]
    pub id: String,

    #[validating("required|min:3|max:180")]
    pub title: String,

    pub done: bool,
}

pub async fn update(Params(todo_request, _): Params<TodoUpdateRequest>) -> impl IntoResponse {
    match todo_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("Todo updated fake successfully".to_string()),
                error: None,
                data: Some(Todo {
                    id: todo_request.id.parse::<PKeyType>().unwrap_or(0),
                    title: todo_request.title,
                    done: todo_request.done,
                    created_at: None,
                    updated_at: Some(now_primitive()),
                    deleted_at: None,
                }),
            }),
        ),

        Err(e) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ApiRosponse {
                success: false,
                message: None,
                error: Some(serde_json::to_value(&e.errors).unwrap_or(serde_json::Value::Null)),
                data: None,
            }),
        ),
    }
}

pub async fn destroy(Path(id): Path<PKeyType>) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(ApiRosponse::<()> {
            success: true,
            message: Some(format!("Todo: {} deleted fake successfully", id)),
            error: None,
            data: None,
        }),
    )
}
