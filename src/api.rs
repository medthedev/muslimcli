use serde::Deserialize;

use crate::config::get_config_data;

#[derive(Deserialize, Debug)]
pub struct Timings {
    #[serde(rename = "Fajr")]
    pub fajr: String,

    #[serde(rename = "Dhuhr")]
    pub dhuhr: String,

    #[serde(rename = "Asr")]
    pub asr: String,

    #[serde(rename = "Maghrib")]
    pub maghrib: String,

    #[serde(rename = "Isha")]
    pub isha: String,
}

#[derive(Deserialize, Debug)]
struct Data {
    timings: Timings,
}

#[derive(Deserialize, Debug)]
struct ApiResponse {
    data: Data,
}

#[derive(Deserialize, Debug)]
struct DuaData {
    arabic: String,
}

#[derive(Deserialize, Debug)]
struct DuaResponse {
    data: DuaData,
}

pub async fn get_data() -> Result<Timings, Box<dyn std::error::Error>> {
    let city = get_config_data("city".to_string())?;
    let country = get_config_data("country".to_string())?;

    let date = chrono::Local::now().format("%d-%m-%Y");

    let url = format!(
        "https://api.aladhan.com/v1/timingsByCity/{}?city={}&country={}",
        date, city, country
    );

    let response = reqwest::get(url).await?;

    let result: ApiResponse = response.json().await?;

    let mut timings = result.data.timings;

    timings.to_12h();

    Ok(timings)
}

pub async fn get_dua() -> Result<String, Box<dyn std::error::Error>> {
    let url = "https://ummahapi.com/api/duas/random";

    let response = reqwest::get(url).await?;

    let result: DuaResponse = response.json().await?;

    Ok(result.data.arabic)
}

impl Timings {
    pub fn to_12h(&mut self) {
        self.fajr = Self::convert_time(&self.fajr);
        self.dhuhr = Self::convert_time(&self.dhuhr);
        self.asr = Self::convert_time(&self.asr);
        self.maghrib = Self::convert_time(&self.maghrib);
        self.isha = Self::convert_time(&self.isha);
    }

    fn convert_time(time: &str) -> String {
        let Some((hour, minute)) = time.split_once(':') else {
            return time.to_string();
        };

        let (Ok(hour), Ok(minute)) = (hour.parse::<u8>(), minute.parse::<u8>()) else {
            return time.to_string();
        };

        if hour > 23 || minute > 59 {
            return time.to_string();
        }

        let period = if hour >= 12 { "PM" } else { "AM" };
        let hour12 = match hour % 12 {
            0 => 12,
            h => h,
        };

        format!("{:02}:{:02} {}", hour12, minute, period)
    }
}
