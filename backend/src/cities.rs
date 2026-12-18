/// Город из каталога проекта.
#[derive(Debug, Clone, Copy)]
pub struct City {
    pub id: &'static str,
    pub name: &'static str,
    pub country: &'static str,
    pub latitude: f64,
    pub longitude: f64,
}

/// Каталог из 6 городов (см. docs/api-contract.md).
pub const CITIES: &[City] = &[
    City { id: "moscow", name: "Москва", country: "Россия", latitude: 55.7558, longitude: 37.6173 },
    City { id: "spb", name: "Санкт-Петербург", country: "Россия", latitude: 59.9343, longitude: 30.3351 },
    City { id: "kazan", name: "Казань", country: "Россия", latitude: 55.7963, longitude: 49.1088 },
    City { id: "ekaterinburg", name: "Екатеринбург", country: "Россия", latitude: 56.8389, longitude: 60.6057 },
    City { id: "novosibirsk", name: "Новосибирск", country: "Россия", latitude: 55.0084, longitude: 82.9357 },
    City { id: "sochi", name: "Сочи", country: "Россия", latitude: 43.5855, longitude: 39.7231 },
];

pub fn all() -> &'static [City] {
    CITIES
}

pub fn find_by_id(id: &str) -> Option<&'static City> {
    CITIES.iter().find(|c| c.id.eq_ignore_ascii_case(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_six_cities() {
        assert_eq!(all().len(), 6);
    }

    #[test]
    fn finds_moscow() {
        let city = find_by_id("moscow").expect("moscow must exist");
        assert_eq!(city.name, "Москва");
        assert_eq!(city.country, "Россия");
    }

    #[test]
    fn unknown_city_is_none() {
        assert!(find_by_id("unknown").is_none());
    }
}
