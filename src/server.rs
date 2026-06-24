use axum::{
    extract::State,
    routing::post,
    Json, Router,
};
use serde::Deserialize;
use crate::app::SharedState;

#[derive(Deserialize)]
pub struct AddDownloadReq {
    pub url: String,
    pub filename: String,
}

async fn add_download_handler(
    State(state): State<SharedState>,
    Json(payload): Json<AddDownloadReq>,
) -> &'static str {
    {
        let mut app_state = state.lock().unwrap();
        app_state.add_download(payload.url, payload.filename);
    }
    "Download added to queue\n"
}

pub async fn run_server(state: SharedState) {
    let app = Router::new()
        .route("/add", post(add_download_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:9876").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
