use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    extract::State,
    response::{Html, Json},
    routing::get,
    Router,
};
use serde_json::{json, Value};

// HTML ditanam langsung ke dalam binary saat compile
const INDEX: &str = include_str!("../static/index.html");

const FACTS: [&str; 7] = [
    "Rust dipilih sebagai bahasa 'paling dicintai' developer di survei Stack Overflow selama bertahun-tahun berturut-turut.",
    "Rust gak punya garbage collector, memori dibersihin otomatis lewat sistem ownership.",
    "Maskot Rust adalah kepiting bernama Ferris, makanya fans Rust sering disebut Rustacean.",
    "Rust mulai sebagai proyek pribadi Graydon Hoare di Mozilla sebelum jadi bahasa resmi.",
    "Compiler Rust terkenal punya pesan error yang detail dan sering langsung kasih saran perbaikan.",
    "Kernel Linux sudah menerima kode Rust sebagai bahasa kedua setelah C.",
    "Cargo, package manager bawaan Rust, bikin build dan manajemen dependency jadi gampang banget.",
];

#[derive(Clone)]
struct AppState {
    visits: Arc<AtomicU64>,
    started: Instant,
}

async fn index(State(state): State<AppState>) -> Html<&'static str> {
    state.visits.fetch_add(1, Ordering::Relaxed);
    Html(INDEX)
}

async fn fact() -> Json<Value> {
    // "Random" sederhana tanpa crate tambahan: pakai nanodetik jam sistem
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as usize;
    Json(json!({ "fact": FACTS[nanos % FACTS.len()] }))
}

async fn stats(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "visits": state.visits.load(Ordering::Relaxed),
        "uptime_seconds": state.started.elapsed().as_secs(),
    }))
}

#[tokio::main]
async fn main() {
    let state = AppState {
        visits: Arc::new(AtomicU64::new(0)),
        started: Instant::now(),
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/api/fact", get(fact))
        .route("/api/stats", get(stats))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Jalan di http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
