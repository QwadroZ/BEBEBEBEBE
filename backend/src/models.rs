use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CityInfo {
    pub id: String,
    pub name: String,
    pub country: String,
}

/// Элемент ответа `GET /api/cities`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CityWeather {
    pub id: String,
    pub name: String,
    pub country: String,
    pub temperature: f64,
    pub weather_code: i64,
    pub weather_text: String,
    pub weather_icon: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CurrentWeather {
    pub temperature: f64,
    pub apparent_temperature: f64,
    pub weather_code: i64,
    pub weather_text: String,
    pub weather_icon: String,
    pub wind_speed: f64,
    pub humidity: i64,
    pub pressure_mmhg: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct DailyForecast {
    pub date: String,
    pub temperature_max: f64,
    pub temperature_min: f64,
}

/// Ответ `GET /api/weather/{id}`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CityForecast {
    pub city: CityInfo,
    pub current: CurrentWeather,
    pub daily: Vec<DailyForecast>,
}
