use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Multipart, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::Serialize;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use uuid::Uuid;

use crate::error::AppError;
use crate::history::History;
use crate::imaging::Operation;

const MAX_UPLOAD_BYTES: usize = 50 * 1024 * 1024;

#[derive(Clone)]
pub struct AppState {
    pub history: Arc<History>,
    pub uploads_dir: PathBuf,
    pub processed_dir: PathBuf,
}

#[derive(Serialize)]
pub struct HistoryItem {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub operation: String,
    pub input_url: String,
    pub output_url: String,
}

impl HistoryItem {
    fn from_entry(entry: crate::history::HistoryEntry) -> Self {
        Self {
            id: entry.id,
            timestamp: entry.timestamp,
            operation: entry.operation,
            input_url: format!("/uploads/{}", entry.input_image),
            output_url: format!("/processed/{}", entry.output_image),
        }
    }
}

pub fn build_router(state: AppState, frontend_dir: PathBuf) -> Router {
    Router::new()
        .route("/api/process", post(process_image))
        .route("/api/history", get(list_history))
        .nest_service("/uploads", ServeDir::new(state.uploads_dir.clone()))
        .nest_service("/processed", ServeDir::new(state.processed_dir.clone()))
        .fallback_service(ServeDir::new(frontend_dir))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn list_history(State(state): State<AppState>) -> Json<Vec<HistoryItem>> {
    let items = state
        .history
        .list()
        .into_iter()
        .map(HistoryItem::from_entry)
        .collect();
    Json(items)
}

async fn process_image(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<HistoryItem>, AppError> {
    let mut image_bytes: Option<Vec<u8>> = None;
    let mut original_filename = String::from("upload.png");
    let mut operation: Option<Operation> = None;

    while let Some(field) = multipart.next_field().await? {
        match field.name().unwrap_or_default() {
            "image" => {
                original_filename = field.file_name().unwrap_or("upload.png").to_string();
                image_bytes = Some(field.bytes().await?.to_vec());
            }
            "params" => {
                let text = field.text().await?;
                operation = Some(serde_json::from_str(&text)?);
            }
            _ => {}
        }
    }

    let image_bytes = image_bytes.ok_or_else(|| anyhow::anyhow!("missing \"image\" field"))?;
    let operation = operation.ok_or_else(|| anyhow::anyhow!("missing \"params\" field"))?;

    let source = image::load_from_memory(&image_bytes)?;
    let result = operation.apply(&source);

    let extension = Path::new(&original_filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png");

    let id = Uuid::new_v4();
    let input_name = format!("{id}_input.{extension}");
    let output_name = format!("{id}_output.png");

    tokio::fs::write(state.uploads_dir.join(&input_name), &image_bytes).await?;
    result.save(state.processed_dir.join(&output_name))?;

    let entry = state
        .history
        .record(operation.name(), input_name, output_name)?;

    Ok(Json(HistoryItem::from_entry(entry)))
}
