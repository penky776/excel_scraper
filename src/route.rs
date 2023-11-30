use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use handler::{index, scrape_excel};
use log::{info, LevelFilter};

use tempfile::TempDir;
use tower_http::services::ServeDir;

use crate::handler::upload;

mod create;
mod error;
mod find;
mod handler;

#[tokio::main]
async fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let temp_dir = TempDir::new()
        .expect("Failed to create temp dir")
        .into_path()
        .to_path_buf();

    info!("temp directory created for file upload: {:?}", temp_dir);

    // build our application with multiple routes
    let app = Router::new()
        .route("/", get(index).post(upload))
        .nest_service("/static", ServeDir::new("assets/static"))
        .route("/scrape_excel", post(scrape_excel))
        .with_state(temp_dir)
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024 * 1024));

    // run it with hyper on localhost:3000
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();

    info!("Server started");
}
