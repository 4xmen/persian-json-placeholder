// main model
use crate::models::Category;

use crate::helper::general::ApiRosponse;
use crate::models::category::{CategoryResource, SingleCategory};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum_params::Params;
use macros::CheckMate;
use rustavel_core::config::database::{DbPoolType, PKeyType};
use rustavel_core::helper::number::random;
use serde::Deserialize;

pub async fn index(State(pool): State<DbPoolType>) -> Result<impl IntoResponse, StatusCode> {
    let sql = r#"
        SELECT * FROM categories
    "#;

    let cats = sqlx::query_as::<_, Category>(sql)
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            println!("{:#?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(CategoryResource::collection(cats)))
}

pub async fn show(State(pool): State<DbPoolType>, Path(slug): Path<String>) -> impl IntoResponse {
    let cat_sql = "SELECT * FROM categories WHERE slug = ?";

    let category = match sqlx::query_as::<_, Category>(cat_sql)
        .bind(&slug)
        .fetch_optional(&pool)
        .await
    {
        Ok(Some(category)) => category,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let parent_sql = "SELECT * FROM categories WHERE id = ?";

    let child_sql = "SELECT * FROM categories WHERE parent_id = ?";

    let parent_id = category.parent_id;

    let (parent, children) = match tokio::try_join!(
        async {
            match parent_id {
                Some(id) => {
                    sqlx::query_as::<_, Category>(parent_sql)
                        .bind(id)
                        .fetch_optional(&pool)
                        .await
                }
                None => Ok(None),
            }
        },
        sqlx::query_as::<_, Category>(child_sql)
            .bind(category.id)
            .fetch_all(&pool),
    ) {
        Ok((parent, children)) => (parent, children),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    Json(SingleCategory::from((category, parent, children))).into_response()
}

// ==========================================
// Requests
// ==========================================

#[derive(CheckMate, Debug, Deserialize)]
pub struct CategoryCreateRequest {
    #[validating("required|min:2|max:128")]
    pub name: String,

    #[validating("nullable|max:1000")]
    pub description: Option<String>,

    #[validating("required|min:2|max:180|lowercase|unique:categories,slug")]
    pub slug: String,

    #[validating("nullable|exists:categories,id")]
    pub parent_id: Option<u64>,

    pub image: Option<String>,

    pub thumb: Option<String>,
}

#[derive(CheckMate, Debug, Deserialize)]
pub struct CategoryUpdateRequest {
    #[validating("required")]
    pub id: PKeyType,

    #[validating("required|min:2|max:128")]
    pub name: String,

    #[validating("nullable|max:1000")]
    pub description: Option<String>,

    #[validating("required|min:2|max:180|lowercase|unique:categories,slug,id")]
    pub slug: String,

    #[validating("nullable|exists:categories,id")]
    pub parent_id: Option<u64>,

    #[validating("nullable|url")]
    pub image: Option<String>,

    #[validating("nullable|url")]
    pub thumb: Option<String>,
}

// ==========================================
// Create
// ==========================================

pub async fn create(
    Params(category_request, _): Params<CategoryCreateRequest>,
) -> impl IntoResponse {
    match category_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("Category inserted fake successfully".to_string()),
                error: None,
                data: Some(Category {
                    id: random(11, 1000) as PKeyType,
                    name: category_request.name,
                    description: category_request.description,
                    slug: category_request.slug,
                    parent_id: category_request.parent_id,
                    image: category_request.image,
                    thumb: category_request.thumb,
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

// ==========================================
// Update
// ==========================================

pub async fn update(
    Params(category_request, _): Params<CategoryUpdateRequest>,
) -> impl IntoResponse {
    match category_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("Category updated fake successfully".to_string()),
                error: None,
                data: Some(Category {
                    id: random(11, 1000) as PKeyType,
                    name: category_request.name,
                    description: category_request.description,
                    slug: category_request.slug,
                    parent_id: category_request.parent_id,
                    image: category_request.image,
                    thumb: category_request.thumb,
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

// ==========================================
// Destroy
// ==========================================

pub async fn destroy(Path(slug): Path<String>) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(ApiRosponse::<()> {
            success: true,
            message: Some(format!("Category: {} deleted fake successfully", slug)),
            error: None,
            data: None,
        }),
    )
}
