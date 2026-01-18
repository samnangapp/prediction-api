use axum::{
    Router,
    routing::get
};
use tokio::net::TcpListener;
use sqlx::{ postgres::PgPoolOptions};
use dotenv::dotenv;

use prediction_api::http::{health, predictions};

#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = PgPoolOptions::new().max_connections(5).connect(&database_url).await.unwrap();

    let router= Router::new()
    .route("/health", get(health::health_check))
    .route("/predictions", get(predictions::get_predictions)).with_state(db);

    // TCP listener setup
    let listener = TcpListener::bind("0.0.0.0:4005").await.unwrap();

    // Start the http server
    axum::serve(listener, router).await.unwrap();
}
