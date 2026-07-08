mod error;
mod history;
mod imaging;
mod server;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use history::History;
use server::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let data_dir = PathBuf::from("data");
    let uploads_dir = data_dir.join("uploads");
    let processed_dir = data_dir.join("processed");
    std::fs::create_dir_all(&uploads_dir)?;
    std::fs::create_dir_all(&processed_dir)?;

    let history = Arc::new(History::load(data_dir.join("history.json"))?);
    let state = AppState {
        history,
        uploads_dir,
        processed_dir,
        samples_dir: PathBuf::from("assets/samples"),
    };

    let app = server::build_router(state, PathBuf::from("web"));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Listening on http://{addr}");
    axum::serve(listener, app).await?;

    Ok(())
}
