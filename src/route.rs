use axum::{
    routing::{get, post},
    Router,
};
use handler::{generate_index, index, scrape_excel};
use log::{info, LevelFilter};

use tower_http::services::ServeDir;

mod create;
mod error;
mod find;
mod handler;

#[tokio::main]
async fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    // build our application with multiple routes
    let app = Router::new()
        .route("/", get(index))
        .nest_service("/static", ServeDir::new("assets/static"))
        .route("/generate_index", post(generate_index))
        .route("/scrape_excel", post(scrape_excel));

    // run it with hyper on localhost:3000
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();

    info!("Server started");
}
