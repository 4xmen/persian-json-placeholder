// main model

use crate::helper::general::ApiRosponse;
use crate::models::User;
use crate::models::post::PostRow;
use crate::models::product::ProductRow;
use crate::models::user::{UserList, UserListResource, UserSingleResource};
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
use sqlx::AssertSqlSafe;

pub async fn index(State(pool): State<DbPoolType>) -> impl IntoResponse {
    let users = sqlx::query_as::<_, UserList>(AssertSqlSafe(format!(
        r#"
        SELECT {}
        FROM users
        WHERE deleted_at IS NULL
    "#,
        UserList::COLUMNS
    )))
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        println!("{:#?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })
    .unwrap_or_default();

    Json(UserListResource::collection(users))
}

pub async fn show(
    State(pool): State<DbPoolType>,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, StatusCode> {
    let (user, posts, products) = tokio::try_join!(
        async {
            sqlx::query_as::<_, UserList>(AssertSqlSafe(format!(
                r#"SELECT {} FROM users
        WHERE deleted_at IS NULL AND id = ? "#,
                UserList::COLUMNS,
            )))
            .bind(id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| {
                println!("{:#?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?
            .ok_or(StatusCode::NOT_FOUND)
        },
        async {
            sqlx::query_as::<_, PostRow>(AssertSqlSafe(format!(
                r#" SELECT {} FROM posts
        WHERE user_id = ?
        ORDER BY created_at DESC
        LIMIT 10
    "#,
                PostRow::COLUMNS
            )))
            .bind(id)
            .fetch_all(&pool)
            .await
            .map_err(|e| {
                println!("{:#?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })
        },
        async {
            sqlx::query_as::<_, ProductRow>(AssertSqlSafe(format!(
                r#"SELECT {} FROM products
        WHERE user_id = ?
        ORDER BY created_at DESC
        LIMIT 10
    "#,
                ProductRow::COLUMNS
            )))
            .bind(id)
            .fetch_all(&pool)
            .await
            .map_err(|e| {
                println!("{:#?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })
        }
    )?;

    Ok((
        StatusCode::OK,
        Json(UserSingleResource::from((user, posts, products))),
    ))
}

#[derive(CheckMate, Debug, Deserialize)]
pub struct UserCreateRequest {
    #[validating("required|min:3|max:180")]
    pub name: String,

    #[validating("required|email|max:180|lowercase|unique:users,email")]
    pub email: String,

    #[validating("required|min:8|max:128|confirmed:password_confirmation")]
    pub password: String,

    pub password_confirmation: String,
}

pub async fn create(Params(user_request, _): Params<UserCreateRequest>) -> impl IntoResponse {
    match user_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("User inserted fake successfully".to_string()),
                error: None,
                data: Some(User {
                    id: random(11, 1000) as PKeyType,
                    name: user_request.name,
                    email: user_request.email,
                    email_verified_at: None,
                    password: user_request.password,
                    remember_token: None,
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
pub struct UserUpdateRequest {
    #[serde(deserialize_with = "apply_normalize_to_string")]
    #[validating("required|exists:users,id")]
    pub id: String,

    #[validating("required|min:3|max:128")]
    pub name: String,

    #[validating("required|email|max:128|lowercase|unique:users,email,id")]
    pub email: String,

    #[validating("nullable|min:8|max:128|confirmed:password_confirmation")]
    pub password: Option<String>,

    pub password_confirmation: Option<String>,
}

pub async fn update(Params(user_request, _): Params<UserUpdateRequest>) -> impl IntoResponse {
    match user_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("User updated fake successfully".to_string()),
                error: None,
                data: Some(User {
                    id: user_request.id.parse().unwrap(),
                    name: user_request.name,
                    email: user_request.email,
                    email_verified_at: None,
                    password: user_request.password.unwrap_or_default(),
                    remember_token: None,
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
            message: Some(format!("User: {} deleted fake successfully", id)),
            error: None,
            data: None,
        }),
    )
}
