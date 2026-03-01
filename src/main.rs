use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type SharedState = Arc<Mutex<HashMap<String, String>>>;

async fn get_var(State(state): State<SharedState>, Path(key): Path<String>) -> impl IntoResponse {
    let data = state.lock().unwrap();
    match data.get(&key) {
        Some(value) => value.clone().into_response(),
        None => (StatusCode::NOT_FOUND, "Key not found").into_response(),
    }
}

async fn set_var(
    State(state): State<SharedState>,
    Path(key): Path<String>,
    body: String,
) -> impl IntoResponse {
    let mut data = state.lock().unwrap();
    data.insert(key, body);
    StatusCode::OK
}

#[tokio::main]
async fn main() {
    let state = SharedState::default();
    let app = Router::new()
        .route("/:key", get(get_var).post(set_var))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("Server running on http://localhost:8080");
    axum::serve(listener, app).await.unwrap();
}
