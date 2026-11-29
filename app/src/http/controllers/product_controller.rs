// main model
use crate::models::{Category, Image, Product};

use crate::helper::general::ApiRosponse;
use crate::helper::paginator::PaginateBuilder;
use crate::http::controllers::post_controller::PaginationQuery;
use crate::models::comment::CommentRow;
use crate::models::product::{ProductRow, ProductRowResource, ProductSingleResource};
use crate::models::user::UserSimple;
use axum::Json;
use axum::extract::{OriginalUri, Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum_params::Params;
use macros::CheckMate;
use rustavel_core::config::database::{DbPoolType, PKeyType};
use rustavel_core::helper::datetime::now_primitive;
use rustavel_core::helper::number::random;
use serde::Deserialize;
use sqlx::AssertSqlSafe;

pub async fn index(
    State(pool): State<DbPoolType>,
    OriginalUri(uri): OriginalUri,
    Query(query): Query<PaginationQuery>,
) -> impl IntoResponse {
    let page = query.page.unwrap_or(1).max(1);
    let max = query.max.or(query.count).unwrap_or(10).clamp(1, 100);

    // Total count
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM products")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    let count = count as usize;

    // Pagination offset
    let offset = (page - 1) * max;

    // Fetch products

    let products: Vec<ProductRow> = sqlx::query_as(AssertSqlSafe(format!(
        r#"
        SELECT {} FROM products
        ORDER BY id DESC
        LIMIT ? OFFSET ?
    "#,
        ProductRow::COLUMNS
    )))
    .bind(max as i64)
    .bind(offset as i64)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    // Convert Product -> ProductResponse
    let data = products
        .into_iter()
        .map(ProductRowResource::from)
        .collect::<Vec<_>>();
    // Build pagination response
    let pagination = PaginateBuilder::new(max, count, page, uri.to_string()).build(data);

    Json(pagination)
}

pub async fn show(State(pool): State<DbPoolType>, Path(slug): Path<String>) -> impl IntoResponse {
    let sql_product = "SELECT * FROM products WHERE slug = ?";

    let product = match sqlx::query_as::<_, Product>(sql_product)
        .bind(&slug)
        .fetch_optional(&pool)
        .await
    {
        Ok(Some(product)) => product,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let sql_user = "SELECT id, name, email FROM users WHERE id = ?";

    let sql_comments = r#"
        SELECT id, email, author, body, created_at
        FROM comments
        WHERE commentable_type = 'Model::Product'
        AND commentable_id = ?
    "#;

    let sql_images = r#"
        SELECT *
        FROM images
        WHERE product_id = ?
    "#;

    let sql_categories = r#"
        SELECT c.id, c.name, c.description, c.slug,
               c.parent_id, c.image, c.thumb
        FROM categories c
        INNER JOIN product_category pc
            ON pc.category_id = c.id
        WHERE pc.product_id = ?
    "#;

    let (user, comments, images, categories) = match tokio::try_join!(
        sqlx::query_as::<_, UserSimple>(sql_user)
            .bind(product.user_id)
            .fetch_one(&pool),
        sqlx::query_as::<_, CommentRow>(sql_comments)
            .bind(product.id)
            .fetch_all(&pool),
        sqlx::query_as::<_, Image>(sql_images)
            .bind(product.id)
            .fetch_all(&pool),
        sqlx::query_as::<_, Category>(sql_categories)
            .bind(product.id)
            .fetch_all(&pool),
    ) {
        Ok(result) => result,
        Err(db_err) => {
            println!("{:?}", db_err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    Json(ProductSingleResource::from((
        product, user, categories, images, comments,
    )))
    .into_response()
}

// ==========================================
// Requests
// ==========================================

#[derive(CheckMate, Debug, Deserialize)]
pub struct ProductCreateRequest {
    #[validating("required|min:2|max:180")]
    pub name: String,

    #[validating("nullable")]
    pub description: Option<String>,

    #[validating("required|min:2|max:180|lowercase|unique:products,slug")]
    pub slug: String,

    #[validating("required")]
    pub price: u64,

    #[validating("required|min:3")]
    pub quantity: i32,

    #[validating("nullable|exists:categories,id")]
    pub category_id: Option<u64>,

    #[validating("nullable|exists:users,id")]
    pub user_id: Option<u64>,

    #[validating("nullable|url")]
    pub image: Option<String>,

    #[validating("nullable|url")]
    pub thumb: Option<String>,
}

#[derive(CheckMate, Debug, Deserialize)]
pub struct ProductUpdateRequest {
    #[validating("required")]
    pub id: PKeyType,

    #[validating("required|unique:products,slug,id")]
    pub slug: String,

    #[validating("required|min:2|max:180")]
    pub name: String,

    #[validating("nullable")]
    pub description: Option<String>,

    #[validating("required")]
    pub price: u64,

    #[validating("required|min:0")]
    pub quantity: i32,

    #[validating("required|exists:categories,id")]
    pub category_id: Option<u64>,

    #[validating("nullable|exists:users,id")]
    pub user_id: Option<u64>,

    #[validating("nullable|url")]
    pub image: Option<String>,

    #[validating("nullable|url")]
    pub thumb: Option<String>,
}

// ==========================================
// Create
// ==========================================

pub async fn create(Params(product_request, _): Params<ProductCreateRequest>) -> impl IntoResponse {
    match product_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("Product inserted fake successfully".to_string()),
                error: None,
                data: Some(Product {
                    id: random(11, 1000) as PKeyType,
                    name: product_request.name,
                    description: product_request.description,
                    slug: product_request.slug,
                    price: product_request.price,
                    quantity: product_request.quantity,
                    category_id: product_request.category_id,
                    user_id: product_request.user_id.unwrap(),
                    image: product_request.image,
                    thumb: product_request.thumb,
                    created_at: Some(now_primitive()),
                    updated_at: Some(now_primitive()),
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

pub async fn update(Params(product_request, _): Params<ProductUpdateRequest>) -> impl IntoResponse {
    match product_request.validate().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiRosponse {
                success: true,
                message: Some("Product updated fake successfully".to_string()),
                error: None,
                data: Some(Product {
                    id: random(11, 1000) as PKeyType,
                    name: product_request.name,
                    description: product_request.description,
                    slug: product_request.slug,
                    price: product_request.price,
                    quantity: product_request.quantity,
                    category_id: product_request.category_id,
                    user_id: product_request.user_id.unwrap(),
                    image: product_request.image,
                    thumb: product_request.thumb,
                    created_at: None,
                    updated_at: Some(now_primitive()),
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
            message: Some(format!("Product: {} deleted fake successfully", slug)),
            error: None,
            data: None,
        }),
    )
}
