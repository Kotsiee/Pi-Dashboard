// use crate::api::prayertimes as pt;
// use axum::{extract::State, routing::get, Json, Router};
// use once_cell::sync::Lazy;
// use serde_json::{json, Value};
use slint::Weak;
// use std::net::SocketAddr;
// use tokio::net::TcpListener;

// pub static PORT: Lazy<u16> = Lazy::new(|| 3000);

#[derive(Clone)]
pub struct AppState {
    pub ui: Weak<crate::MainWindow>,
}

// fn new_router(app_state: AppState) -> Router {
//     Router::new()
//         .route("/api/prayers", get(pt::set_prayer_times))
//         .with_state(app_state)
// }

// pub async fn build_server(app_state: AppState) {
//     let router = new_router(app_state);
//     let addr: SocketAddr = format!("0.0.0.0:{}", *PORT).parse().unwrap();
//     let listener = TcpListener::bind(addr).await.unwrap();
//     axum::serve(listener, router).await.unwrap();
// }
