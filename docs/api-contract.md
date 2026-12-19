# Контракт HTTP API (финальная версия)

Базовый URL: `http://127.0.0.1:3000`.
Формат обмена: JSON (UTF-8), `Content-Type: application/json`.
Frontend получает данные **только** с нашего backend и не обращается к Open-Meteo напрямую.

## Эндпоинты

| Метод | Путь | Назначение |
|---|---|---|
| GET | `/api/health` | Проверка работоспособности |
| GET | `/api/cities` | Список городов с текущей погодой |
| GET | `/api/weather/{id}` | Подробный прогноз по городу |

---

## GET /api/health

Ответ `200 OK`:

```json
{ "status": "ok" }
```

| Поле | Тип | Пример | Обязательное | Описание |
|---|---|---|---|---|
| `status` | string | `"ok"` | да | Сервер работает |

---

## GET /api/cities

Ответ `200 OK` — массив из 6 объектов (по одному на город каталога, порядок фиксирован):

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

| Поле | Тип | Единица | Пример | Обязательное | Описание |
|---|---|---|---|---|---|
| `id` | string | — | `"moscow"` | да | Идентификатор города из каталога |
| `name` | string | — | `"Москва"` | да | Название города |
| `country` | string | — | `"Россия"` | да | Страна |
| `temperature` | number | °C | `21.4` | да | Текущая температура (1 знак после запятой) |
| `weather_code` | integer | — | `1` | да | Код погоды WMO |
| `weather_text` | string | — | `"Преимущественно ясно"` | да | Русское описание погоды |
| `weather_icon` | string | — | `"🌤️"` | да | Иконка-эмодзи |

---

## GET /api/weather/{id}

Параметры пути:

| Параметр | Тип | Пример | Описание |
|---|---|---|---|
| `id` | string | `moscow` | Идентификатор города из каталога (регистр не важен) |

Ответ `200 OK`:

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
    { "date": "2026-12-18", "temperature_max": 23.0, "temperature_min": 14.2 },
    { "date": "2026-12-19", "temperature_max": 22.0, "temperature_min": 13.0 },
    { "date": "2026-12-20", "temperature_max": 21.0, "temperature_min": 12.0 },
    { "date": "2026-12-21", "temperature_max": 20.0, "temperature_min": 11.0 },
    { "date": "2026-12-22", "temperature_max": 19.0, "temperature_min": 10.0 }
  ]
}
```

### Объект `city`

| Поле | Тип | Пример | Обязательное |
|---|---|---|---|
| `id` | string | `"moscow"` | да |
| `name` | string | `"Москва"` | да |
| `country` | string | `"Россия"` | да |

### Объект `current`

| Поле | Тип | Единица | Пример | Обязательное | Описание |
|---|---|---|---|---|---|
| `temperature` | number | °C | `21.4` | да | Текущая температура |
| `apparent_temperature` | number | °C | `20.1` | да | «Ощущается как» |
| `weather_code` | integer | — | `1` | да | Код погоды WMO |
| `weather_text` | string | — | `"Преимущественно ясно"` | да | Русское описание |
| `weather_icon` | string | — | `"🌤️"` | да | Иконка-эмодзи |
| `wind_speed` | number | м/с | `3.5` | да | Скорость ветра (1 знак) |
| `humidity` | integer | % | `54` | да | Влажность |
| `pressure_mmhg` | integer | мм рт. ст. | `748` | да | Атмосферное давление |

### Массив `daily`

3–5 элементов (Open-Meteo возвращает 5 дней при `forecast_days=5`).

| Поле | Тип | Единица | Пример | Обязательное | Описание |
|---|---|---|---|---|---|
| `date` | string | — | `"2026-12-18"` | да | Дата в формате `YYYY-MM-DD` |
| `temperature_max` | number | °C | `23.0` | да | Дневной максимум |
| `temperature_min` | number | °C | `14.2` | да | Ночной минимум |

---

## Правила округления и единицы

| Величина | Правило |
|---|---|
| Температура (`temperature`, `apparent_temperature`, `temperature_max`, `temperature_min`) | °C, 1 знак после запятой |
| Ветер (`wind_speed`) | м/с, 1 знак после запятой; запрашивается с `wind_speed_unit=ms` |
| Давление (`pressure_mmhg`) | `round(pressure_msl_гПа × 0.750062)`, целое число мм рт. ст. |
| Влажность (`humidity`) | `round(relative_humidity_2m)`, целое число % |

## Ошибки

Единый формат тела ошибки:

```json
{ "error": { "code": "city_not_found", "message": "Город не найден" } }
```

| HTTP | Код | Когда | Пример `message` |
|---|---|---|---|
| 400 | — | Не используется: эндпоинты не принимают тело/query-параметры | — |
| 404 | `city_not_found` | Неизвестный `id` города в `/api/weather/{id}` | `Город не найден` |
| 404 | `not_found` | Неизвестный маршрут `/api/*` | `Маршрут не найден` |
| 502 | `upstream_error` | Open-Meteo недоступен, вернул не-2xx, невалидный JSON, неполные данные или таймаут 10 с | `Open-Meteo вернул HTTP 500 Service Unavailable` |
| 500 | `internal_error` | Внутренняя ошибка backend | `Ошибка фоновой задачи: ...` |

Примеры:

```json
{ "error": { "code": "city_not_found", "message": "Город не найден" } }
```

```json
{ "error": { "code": "not_found", "message": "Маршрут не найден" } }
```

```json
{ "error": { "code": "upstream_error", "message": "Open-Meteo вернул HTTP 503 Service Unavailable" } }
```

## Список городов (каталог)

| id | Название | Страна | Широта | Долгота |
|---|---|---|---|---|
| moscow | Москва | Россия | 55.7558 | 37.6173 |
| spb | Санкт-Петербург | Россия | 59.9343 | 30.3351 |
| kazan | Казань | Россия | 55.7963 | 49.1088 |
| ekaterinburg | Екатеринбург | Россия | 56.8389 | 60.6057 |
| novosibirsk | Новосибирск | Россия | 55.0084 | 82.9357 |
| sochi | Сочи | Россия | 43.5855 | 39.7231 |

## Таблица WMO-кодов

| Код | `weather_text` | `weather_icon` |
|---|---|---|
| 0 | Ясно | ☀️ |
| 1 | Преимущественно ясно | 🌤️ |
| 2 | Переменная облачность | ⛅ |
| 3 | Пасмурно | ☁️ |
| 45, 48 | Туман | 🌫️ |
| 51 | Слабая морось | 🌦️ |
| 53 | Морось | 🌦️ |
| 55 | Сильная морось | 🌦️ |
| 56, 57 | Ледяная морось | 🌧️ |
| 61 | Слабый дождь | 🌧️ |
| 63 | Дождь | 🌧️ |
| 65 | Сильный дождь | 🌧️ |
| 66, 67 | Ледяной дождь | 🌧️ |
| 71 | Слабый снег | ❄️ |
| 73 | Снег | ❄️ |
| 75 | Сильный снег | ❄️ |
| 77 | Снежные зёрна | ❄️ |
| 80 | Слабый ливень | 🌧️ |
| 81 | Ливень | 🌧️ |
| 82 | Сильный ливень | 🌧️ |
| 85 | Слабый снегопад | ❄️ |
| 86 | Сильный снегопад | ❄️ |
| 95 | Гроза | ⛈️ |
| 96, 99 | Гроза с градом | ⛈️ |
| прочие | Погода не определена | ❔ |

## Запрос к Open-Meteo (внутренний)

`GET https://api.open-meteo.com/v1/forecast` (базовый URL переопределяется `OPEN_METEO_BASE_URL` для тестов):

- `latitude`, `longitude` — координаты города;
- `current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,pressure_msl,wind_speed_10m`;
- `daily=temperature_2m_max,temperature_2m_min`;
- `forecast_days=5`, `timezone=auto`, `wind_speed_unit=ms`.

## Примеры curl

```bash
# health
curl http://127.0.0.1:3000/api/health

# список городов
curl http://127.0.0.1:3000/api/cities

# прогноз по Москве
curl http://127.0.0.1:3000/api/weather/moscow

# неизвестный город → 404 city_not_found
curl -i http://127.0.0.1:3000/api/weather/unknown

# неизвестный API-маршрут → 404 not_found
curl -i http://127.0.0.1:3000/api/unknown

# пример ответа при недоступном Open-Meteo → 502 upstream_error
curl -i http://127.0.0.1:3000/api/cities
```

## Примечание для frontend

Все запросы страниц (`/api/cities`, `/api/weather/{id}`) идут на относительные пути
этого же origin (`http://127.0.0.1:3000`); прямых запросов к Open-Meteo из браузера нет.
