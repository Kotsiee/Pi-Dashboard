use chrono::Local;
use chrono_tz::Europe::London;
use slint::SharedString;
use tokio::time::{sleep, Duration};

use crate::api::AppState;

pub async fn updateTime(state: AppState) {
    loop {
        let london_now = Local::now().with_timezone(&London);
        let formatted = london_now.format("%H:%M").to_string();
        let seconds: String = london_now.format("%S").to_string();
        let date: String = london_now.format("%A\n%d %B %Y").to_string();

        slint::invoke_from_event_loop({
            let ui_weak = state.ui.clone();
            let formatted = formatted.clone();
            let seconds = seconds.clone();
            let date = date.clone();
            move || {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_current_time(SharedString::from(formatted));
                    ui.set_current_seconds(SharedString::from(seconds));
                    ui.set_current_date(SharedString::from(date));
                }
            }
        })
        .ok();

        sleep(Duration::from_secs(1)).await;
    }
}
