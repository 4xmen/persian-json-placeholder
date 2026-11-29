// ==========================================
// Requests
// ==========================================

use macros::CheckMate;
use rustavel_core::config::database::PKeyType;
use serde::Deserialize;

#[allow(unused)]
#[derive(CheckMate, Debug, Deserialize)]
pub struct CommentCreateRequest {
    #[validating("required|min:2|max:5000")]
    pub body: String,

    #[validating("required|min:2|max:180")]
    pub author: String,

    #[validating("required|email|max:180|lowercase")]
    pub email: String,

    #[validating("required|in:Model::Product,Model::Post")]
    pub commentable_type: String,

    #[validating("required")]
    pub commentable_id: PKeyType,
}
//
// // ==========================================
// // Create
// // ==========================================
//
// pub async fn create(
//     Params(comment_request, _): Params<CommentCreateRequest>,
// ) -> impl IntoResponse {
//     match comment_request.validate().await {
//         Ok(_) => {
//             (
//                 StatusCode::OK,
//                 Json(ApiRosponse {
//                     success: true,
//                     message: Some("Comment inserted fake successfully".to_string()),
//                     error: None,
//                     data: Some(Comment {
//                         id: random(11, 1000) as PKeyType,
//                         body: comment_request.body,
//                         author: comment_request.author,
//                         email: comment_request.email,
//                         commentable_type: comment_request.commentable_type,
//                         commentable_id: comment_request.commentable_id,
//                         created_at: Some(now_primitive()),
//                         updated_at: Some(now_primitive()),
//                     }),
//                 }),
//             )
//         }
//
//         Err(e) => {
//             (
//                 StatusCode::UNPROCESSABLE_ENTITY,
//                 Json(ApiRosponse {
//                     success: false,
//                     message: None,
//                     error: Some(
//                         serde_json::to_value(&e.errors)
//                             .unwrap_or(serde_json::Value::Null),
//                     ),
//                     data: None,
//                 }),
//             )
//         }
//     }
// }
//
// // ==========================================
// // Destroy
// // ==========================================
//
// pub async fn destroy(
//     Path(id): Path<PKeyType>,
// ) -> impl IntoResponse {
//     (
//         StatusCode::OK,
//         Json(ApiRosponse::<()> {
//             success: true,
//             message: Some(format!(
//                 "Comment: {} deleted fake successfully",
//                 id
//             )),
//             error: None,
//             data: None,
//         }),
//     )
// }
