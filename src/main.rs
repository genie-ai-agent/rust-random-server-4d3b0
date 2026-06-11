use axum::{routing::get, Json, Router};
use rand::Rng;
use serde::Serialize;
use std::net::SocketAddr;

#[derive(Serialize)]
struct RandomResponse {
    value: u32,
    min: u32,
    max: u32,
}

async fn root() -> &'static str {
    "rust-random-server: GET /random or /random?min=1&max=100"
}

#[derive(serde::Deserialize)]
struct RangeQuery {
    min: Option<u32>,
    max: Option<u32>,
}

async fn random(
    axum::extract::Query(q): axum::extract::Query<RangeQuery>,
) -> Json<RandomResponse> {
    let min = q.min.unwrap_or(0);
    let max = q.max.unwrap_or(u32::MAX);
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let value = if lo == hi {
        lo
    } else {
        rand::thread_rng().gen_range(lo..=hi)
    };
    Json(RandomResponse { value, min: lo, max: hi })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/random", get(random));

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
