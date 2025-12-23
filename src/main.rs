use axum::{Extension, Router, routing::get};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

pub struct Counter {
    count: Mutex<i64>,
}

impl Counter {
    pub fn new() -> Self {
        Self {
            count: Mutex::new(0),
        }
    }

    pub fn increment(&self) {
        let mut count = self.count.lock().unwrap();
        *count += 1;
    }

    pub fn get_count(&self) -> i64 {
        self.count.lock().unwrap().clone()
    }
}

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    let shared_state = Arc::new(Counter::new());

    let app = Router::new()
        .route("/", get(handler_visite))
        .layer(Extension(shared_state));

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

    async fn handler_visite(Extension(counter): Extension<Arc<Counter>>) -> String {
        counter.increment();
        format!("Nombre de visites: {}", counter.get_count())
    }
}
