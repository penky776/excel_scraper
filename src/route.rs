use axum::{
    routing::{get, post},
    Router,
};
use handler::{genrate_index, home, scrape_excel};

mod create;
mod error;
mod find;
mod handler;

#[tokio::main]
async fn main() {
    // build our application with multiple routes
    let app = Router::new()
        .route("/", get(home))
        .route("/genrate_index", post(genrate_index))
        .route("/scrape_excel", post(scrape_excel));

    // run it with hyper on localhost:3000
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}
