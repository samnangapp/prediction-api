use axum::{Json, extract::{State, Query}};
use serde::{Serialize, Deserialize};
use sqlx::PgPool;


#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Prediction {
    product_id: String,
    value: f64,
}

// add this struct to handle query parameters if needed
#[derive(Deserialize)]
pub struct PredictionParams {
    product_id: String,
}

pub async fn get_predictions(
    State(db): State<PgPool>,
    Query(params): Query<PredictionParams>,
) -> Json<Prediction> {
    // Query example: SELECT product_id, value FROM predictions WHERE product_id = $1
    let prediction = sqlx::query_as!(
        Prediction,
        "SELECT product_id, value FROM predictions WHERE product_id = $1",
        params.product_id
    )
    .fetch_one(&db)
    .await
    .unwrap();

    Json(prediction)
}
