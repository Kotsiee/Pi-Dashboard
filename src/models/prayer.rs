use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(non_snake_case)]
pub struct Timings {
    pub Fajr: String,
    pub Sunrise: String,
    pub Dhuhr: String,
    pub Asr: String,
    pub Sunset: String,
    pub Maghrib: String,
    pub Isha: String,
    pub Imsak: String,
    pub Midnight: String,
    pub Firstthird: String,
    pub Lastthird: String,
}

#[derive(Debug, Deserialize)]
pub struct Data {
    pub timings: Timings,
}

#[derive(Debug, Deserialize)]
pub struct SalahCalendarResponse {
    pub code: i32,
    pub data: Data,
}
