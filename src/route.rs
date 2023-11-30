use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use handler::{index, scrape_excel};
use log::{info, LevelFilter};

use tempfile::TempDir;
use tower_http::services::ServeDir;
use uuid::Uuid;

use crate::handler::upload;

mod create;
mod error;
mod find;
mod handler;

#[derive(Clone, Debug)]
pub struct AppState {
    state: Arc<std::sync::Mutex<HashMap<Uuid, PathBuf>>>,
}

#[tokio::main]
async fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let state = AppState {
        state: Arc::new(Mutex::new(HashMap::new())),
    };

    // build our application with multiple routes
    let app = Router::new()
        .route("/", get(index).post(upload))
        .nest_service("/static", ServeDir::new("assets/static"))
        .route("/scrape_excel", post(scrape_excel))
        .with_state(state)
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024 * 1024));

    // run it with hyper on localhost:3000
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();

    info!("Server started");
}
