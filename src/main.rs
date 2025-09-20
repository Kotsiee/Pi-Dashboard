use std::{sync::Arc, thread};
use tokio::runtime::Runtime;

slint::include_modules!(); // gives you `MainWindow` from your .slint

mod api;
mod models;
use crate::api::prayertimes::update_ui_with_prayers;
use crate::api::router::AppState;
use crate::api::time::updateTime;
fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    let ui_weak = app.as_weak();

    thread::spawn(move || {
        let rt: Runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async move {
            let state = AppState {
                ui: ui_weak.clone(),
            };

            update_ui_with_prayers(state.clone()).await;
            updateTime(state.clone()).await;
        });
    });

    app.run()
}
