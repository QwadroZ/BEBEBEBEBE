# Контракт HTTP API (черновик)

Базовый URL: `http://127.0.0.1:3000`.
Frontend получает данные **только** с нашего backend и не обращается к Open-Meteo напрямую.

## Эндпоинты

| Метод | Путь | Назначение |
|---|---|---|
| GET | `/api/health` | Проверка работоспособности |
| GET | `/api/cities` | Список городов с текущей погодой |
| GET | `/api/weather/{id}` | Подробный прогноз по городу |

### GET /api/health

`200 OK`

```json
{ "status": "ok" }
```

### GET /api/cities

`200 OK` — массив объектов:

```json
[
  {
    "id": "moscow",
    "name": "Москва",
    "country": "Россия",
    "temperature": 21.4,
    "weather_code": 1,
    "weather_text": "Преимущественно ясно",
    "weather_icon": "🌤️"
  }
]
```

### GET /api/weather/{id}

`200 OK`:

```json
{
  "city": { "id": "moscow", "name": "Москва", "country": "Россия" },
  "current": {
    "temperature": 21.4,
    "apparent_temperature": 20.1,
    "weather_code": 1,
    "weather_text": "Преимущественно ясно",
    "weather_icon": "🌤️",
    "wind_speed": 3.5,
    "humidity": 54,
    "pressure_mmhg": 748
  },
  "daily": [
    { "date": "2026-12-16", "temperature_max": 23.0, "temperature_min": 14.2 }
  ]
}
```

Поля `current`: температура и «ощущается как» в °C, ветер в м/с, влажность в %, давление в мм рт. ст.
Поля `daily`: 5 дней (допускается 3–5), дата в формате `YYYY-MM-DD`, максимум/минимум в °C.

## Формат ошибок

```json
{ "error": { "code": "city_not_found", "message": "Город не найден" } }
```

| HTTP | Код | Когда |
|---|---|---|
| 404 | `city_not_found` | Неизвестный id города |
| 502 | `upstream_error` | Open-Meteo недоступен или вернул некорректный ответ |
| 500 | `internal_error` | Внутренняя ошибка backend |

## Список городов

| id | Название | Страна | Широта | Долгота |
|---|---|---|---|---|
| moscow | Москва | Россия | 55.7558 | 37.6173 |
| spb | Санкт-Петербург | Россия | 59.9343 | 30.3351 |
| kazan | Казань | Россия | 55.7963 | 49.1088 |
| ekaterinburg | Екатеринбург | Россия | 56.8389 | 60.6057 |
| novosibirsk | Новосибирск | Россия | 55.0084 | 82.9357 |
| sochi | Сочи | Россия | 43.5855 | 39.7231 |

## Технические требования к данным

- Давление Open-Meteo отдаёт в гПа; `мм рт. ст. = гПа × 0.750062`, округление до целого.
- Ветер запрашивается с `wind_speed_unit=ms` (м/с).
- `weather_code` — код WMO; маппинг на русский текст и иконку-эмодзи выполняет backend.
- Параметры запроса к Open-Meteo: `current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,pressure_msl,wind_speed_10m`,
  `daily=temperature_2m_max,temperature_2m_min`, `forecast_days=5`, `timezone=auto`, `wind_speed_unit=ms`.
