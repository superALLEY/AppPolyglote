use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::net::SocketAddr;
use time::{OffsetDateTime, format_description::well_known::Iso8601};
use hyper::Server; // <-- hyper Server est utilisé pour bind

#[derive(Serialize, Deserialize, Clone)]
struct TraceEntry {
    service: String,
    language: String,
    info: serde_json::Value,
    timestamp: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct Payload {
    message: String,
    trace: Vec<TraceEntry>,
}

async fn ping() -> &'static str {
    "ok"
}

async fn step_b(Json(payload): Json<Payload>) -> Json<Payload> {
    let mut payload = payload;

    payload.message = payload.message.chars().rev().collect();

    payload.trace.push(TraceEntry {
        service: "service-b".to_string(),
        language: "Rust".to_string(),
        info: serde_json::json!({"reversed": true}),
        timestamp: OffsetDateTime::now_utc()
            .format(&Iso8601::DEFAULT)
            .expect("Failed to format timestamp"),
    });

    let client = Client::new();
    match client
        .post("http://127.0.0.1:9003/stepC")
        .json(&payload)
        .send()
        .await
    {
        Ok(resp) => match resp.json::<Payload>().await {
            Ok(data) => Json(data),
            Err(_) => Json(payload.clone()),
        },
        Err(_) => Json(payload.clone()),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/ping", get(ping))
        .route("/stepB", post(step_b));

    let addr = SocketAddr::from(([127, 0, 0, 1], 9002));
    println!("Service B listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}
