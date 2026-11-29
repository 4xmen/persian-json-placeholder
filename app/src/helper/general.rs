use rustavel_core::config::CONFIG;
use serde::Serialize;

pub fn asset_url(path: Option<&str>) -> Option<String> {
    path.map(|path| {
        format!(
            "{}/{}",
            CONFIG.app.url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    })
}

#[derive(serde::Serialize)]
pub struct ApiRosponse<T: Serialize> {
    pub success: bool,
    pub error: Option<serde_json::Value>,
    pub message: Option<String>,
    pub data: Option<T>,
}
