use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Multipart, Path as UrlPath, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::Serialize;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use uuid::Uuid;

use crate::error::AppError;
use crate::history::{History, HistoryEntry};
use crate::imaging::Operation;

const MAX_UPLOAD_BYTES: usize = 50 * 1024 * 1024;
const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

#[derive(Clone)]
pub struct AppState {
    pub history: Arc<History>,
    pub uploads_dir: PathBuf,
    pub processed_dir: PathBuf,
    pub samples_dir: PathBuf,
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
    fn from_entry(entry: HistoryEntry) -> Self {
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
        .route("/api/history", get(list_history).delete(clear_history))
        .route("/api/history/:id", delete(delete_history_item))
        .route("/api/samples", get(list_samples))
        .nest_service("/uploads", ServeDir::new(state.uploads_dir.clone()))
        .nest_service("/processed", ServeDir::new(state.processed_dir.clone()))
        .nest_service("/samples", ServeDir::new(state.samples_dir.clone()))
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

/// Best-effort removal of the files a history entry points at; the entry is
/// already gone from the log, so a missing file is not an error.
async fn remove_entry_files(state: &AppState, entry: &HistoryEntry) {
    let _ = tokio::fs::remove_file(state.uploads_dir.join(&entry.input_image)).await;
    let _ = tokio::fs::remove_file(state.processed_dir.join(&entry.output_image)).await;
}

async fn delete_history_item(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<Uuid>,
) -> Result<StatusCode, AppError> {
    match state.history.remove(id)? {
        Some(entry) => {
            remove_entry_files(&state, &entry).await;
            Ok(StatusCode::NO_CONTENT)
        }
        None => Ok(StatusCode::NOT_FOUND),
    }
}

async fn clear_history(State(state): State<AppState>) -> Result<StatusCode, AppError> {
    for entry in state.history.clear()? {
        remove_entry_files(&state, &entry).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Lists bundled sample images so the frontend can offer one-click inputs.
async fn list_samples(State(state): State<AppState>) -> Result<Json<Vec<String>>, AppError> {
    let mut names = Vec::new();
    let mut dir = match tokio::fs::read_dir(&state.samples_dir).await {
        Ok(dir) => dir,
        Err(_) => return Ok(Json(names)),
    };
    while let Some(entry) = dir.next_entry().await? {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_image = Path::new(&name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
            .unwrap_or(false);
        if is_image {
            names.push(name);
        }
    }
    names.sort();
    Ok(Json(names))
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

    let extension = Path::new(&original_filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png");

    let id = Uuid::new_v4();
    let input_name = format!("{id}_input.{extension}");
    let output_name = format!("{id}_output.png");

    tokio::fs::write(state.uploads_dir.join(&input_name), &image_bytes).await?;

    // Decoding, processing, and PNG encoding are CPU-bound and can take
    // hundreds of milliseconds on large images; run them off the async
    // runtime so other requests aren't starved.
    let output_path = state.processed_dir.join(&output_name);
    let op_name = operation.name();
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let source = image::load_from_memory(&image_bytes)?;
        let result = operation.apply(&source);
        result.save(output_path)?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)??;

    let entry = state.history.record(op_name, input_name, output_name)?;

    Ok(Json(HistoryItem::from_entry(entry)))
}
