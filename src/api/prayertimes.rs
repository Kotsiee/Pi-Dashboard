use crate::{api::AppState, models::prayer::SalahCalendarResponse, vals_prayer_times, Theme};
use axum::{extract::State, Json};
use chrono::Local;
use reqwest::Client;
use serde_json::{json, Value};
use slint::{invoke_from_event_loop, Color, SharedString};

async fn get_prayer_times() -> Result<SalahCalendarResponse, reqwest::Error> {
    let client = Client::new();
    let today = Local::now().format("%d-%m-%Y").to_string();

    let resp = client
        .get("https://api.aladhan.com/v1/timings")
        .query(&[
            ("latitude", "53.14417"),
            ("longitude", "0.337636"),
            ("method", "3"),
            ("school", "1"),
            ("tune", "0,0,0,0,0,0,0,0,0,0,0,0"),
            ("timezonestring", "Europe/London"),
            ("date", today.as_str()),
            ("adjustment", "0"),
        ])
        .send()
        .await?
        .json::<SalahCalendarResponse>()
        .await?;

    Ok(resp)
}

pub async fn update_ui_with_prayers(state: AppState) {
    if let Ok(value) = get_prayer_times().await {
        let timings = value.data.timings;

        invoke_from_event_loop({
            let ui_weak = state.ui.clone();
            move || {
                if let Some(ui) = ui_weak.upgrade() {
                    let prayer_times = vals_prayer_times {
                        Asr: timings.Asr.into(),
                        Dhuhr: timings.Dhuhr.into(),
                        Fajr: timings.Fajr.into(),
                        Firstthird: timings.Firstthird.into(),
                        Imsak: timings.Imsak.into(),
                        Isha: timings.Isha.into(),
                        Lastthird: timings.Lastthird.into(),
                        Maghrib: timings.Maghrib.into(),
                        Midnight: timings.Midnight.into(),
                        Sunrise: timings.Sunrise.into(),
                        Sunset: timings.Sunset.into(),
                    };
                    ui.set_prayer_time(prayer_times);
                }
            }
        })
        .ok();
    }
}
