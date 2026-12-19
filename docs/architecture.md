# Архитектура проекта «Погода» (Issue #29)

Документ описывает устройство приложения: поток данных, модули backend и frontend,
принятые технические решения. Контракт HTTP API — в [api-contract.md](api-contract.md).

## Общая схема

```mermaid
flowchart LR
    B["Браузер<br/>HTML + CSS + Vanilla JS"] -->|"HTTP, localhost:3000"| A["Backend<br/>Rust + Axum"]
    A -->|"GET /api/cities, /api/weather/{id}"| A2["handlers → transform → models"]
    A2 --> W["weather_api.rs<br/>reqwest, таймаут 10 с"]
    W -->|"HTTPS, wind_speed_unit=ms"| O["Open-Meteo API"]
    A -->|"ServeDir: frontend/"| F["Статика<br/>index, cities, forecast, 404"]
```

Ключевое правило: браузер общается **только** с нашим backend на `127.0.0.1:3000`
и не обращается к Open-Meteo напрямую. Backend запрашивает Open-Meteo, преобразует
ответ (единицы, WMO-коды, DTO) и отдаёт JSON по контракту.

## Поток данных пользовательского сценария

```mermaid
sequenceDiagram
    participant U as Пользователь
    participant FE as Frontend (JS)
    participant BE as Backend (Axum)
    participant OM as Open-Meteo

    U->>FE: / (welcome)
    U->>FE: клик «Перейти к прогнозу погоды» → /cities.html
    FE->>BE: GET /api/cities
    BE->>OM: 6 параллельных запросов /v1/forecast (JoinSet)
    OM-->>BE: current (t°C, wind m/s, humidity, pressure hPa, weather_code)
    BE-->>FE: [{id, name, country, temperature, weather_code, weather_text, weather_icon}]
    U->>FE: клик по карточке → /forecast.html?id=moscow
    FE->>BE: GET /api/weather/moscow
    BE->>OM: GET /v1/forecast (current + daily, forecast_days=5, timezone=auto)
    OM-->>BE: current + daily arrays
    BE-->>FE: {city, current, daily[5]}
    FE->>FE: format.js → DOM (textContent), chart.js → Chart.js (CDN)
```

## Backend (`backend/`)

| Файл | Ответственность |
|---|---|
| `src/main.rs` | Точка входа: инициализация `tracing` (`RUST_LOG`, по умолчанию `info`), запуск сервера на `127.0.0.1:3000` |
| `src/lib.rs` | `app()` — сборка роутера: API-роутеры, JSON 404 для `/api/*`, статика `ServeDir` с HTML-404, `TraceLayer` |
| `src/cities.rs` | Каталог из 6 городов (`City { id, name, country, latitude, longitude }`), `all()`, `find_by_id()` |
| `src/weather_api.rs` | HTTP-клиент Open-Meteo (`reqwest`, таймаут 10 с, `LazyLock`), `build_url()` с `wind_speed_unit=ms`, `ensure_success()`, `parse_forecast()`; базовый URL переопределяется `OPEN_METEO_BASE_URL` |
| `src/weather_codes.rs` | `describe(code)` — маппинг WMO-кодов в русский текст и иконку-эмодзи (неизвестный код → «Погода не определена» ❔) |
| `src/transform.rs` | `to_city_weather()`, `to_city_forecast()`; давление `гПа × 0.750062` → мм рт. ст., округления, валидация полноты ответа |
| `src/models.rs` | DTO контракта: `CityInfo`, `CityWeather`, `CurrentWeather`, `DailyForecast`, `CityForecast` |
| `src/error.rs` | `AppError` (`NotFound`, `RouteNotFound`, `Upstream`, `Internal`) → JSON `{"error":{"code","message"}}`, статусы 404/502/500, логирование, `From<reqwest::Error>` |
| `src/handlers/health.rs` | `GET /api/health` → `{"status":"ok"}` |
| `src/handlers/cities.rs` | `GET /api/cities` — параллельные запросы (`tokio::task::JoinSet`), порядок городов сохраняется |
| `src/handlers/forecast.rs` | `GET /api/weather/{id}` — поиск города, запрос, преобразование; неизвестный id → 404 |
| `tests/api_tests.rs` | Интеграционные тесты с локальным моком Open-Meteo (без сети) |

## Frontend (`frontend/`)

| Файл | Ответственность |
|---|---|
| `index.html` | Приветственная страница: заголовок, описание, кнопка «Перейти к прогнозу погоды» → `cities.html` |
| `cities.html` | Список городов: `#cities-grid`, `#status`, `#error` с кнопкой «Повторить» |
| `forecast.html` | Прогноз: `#city-name`, `#city-country`, блок текущей погоды, `#daily-forecast`, `#chart-section` + `canvas#temperature-chart`, `#status`, `#error` |
| `404.html` | Страница «Страница не найдена» со ссылками на главную и список городов |
| `css/style.css` | Базовые переменные, шапка, кнопки, фокус, футер, общие блоки статуса/ошибок |
| `css/cities.css` | Сетка карточек: 3 колонки (десктоп) / 2 / 1, стили карточек |
| `css/forecast.css` | Карточка текущей погоды, список дней, блок графика, адаптив |
| `css/404.css` | Стили страницы 404 |
| `js/api.js` | `apiGet(path, {timeoutMs})` — `fetch` + `AbortController` (15 с), разбор ошибок контракта в `{ok, data}` / `{ok:false,status,code,message}` |
| `js/format.js` | `window.WeatherFormat`: температура, ветер, давление, влажность, день/дата без сдвига часового пояса; `null` → `—` |
| `js/cities.js` | Загрузка `/api/cities`, рендер карточек через DOM API и `textContent`, `aria-label`, состояния загрузки/ошибки |
| `js/forecast.js` | Чтение `id` из URL, загрузка `/api/weather/{id}`, заполнение полей, 5 дней, обработка 404/502/500/таймаута/сети, событие `forecast:loaded` |
| `js/chart.js` | График Chart.js (дневной максимум и ночной минимум), русские подписи, скрытие блока при недоступности CDN, повторная отрисовка на `load` |

## Ключевые технические решения

- **Axum 0.7 + tokio** — лёгкий асинхронный backend; статика раздаётся тем же сервером (`tower-http::ServeDir`), один процесс и один порт `127.0.0.1:3000`.
- **Единицы измерения:** давление Open-Meteo приходит в гПа и пересчитывается `мм рт. ст. = гПа × 0.750062` с округлением до целого; ветер запрашивается с `wind_speed_unit=ms` и остаётся в м/с; влажность — целые проценты.
- **WMO-коды:** `weather_code` превращается в `weather_text` и `weather_icon` на backend, чтобы frontend не дублировал таблицу.
- **Формат ошибок:** единый JSON `{"error":{"code","message"}}`; коды `city_not_found` (404), `not_found` (404 для маршрута), `upstream_error` (502), `internal_error` (500).
- **Устойчивость:** проверка HTTP-статуса и JSON Open-Meteo, валидация полноты `current`/`daily`, таймаут 10 с; любые проблемы upstream → `502 upstream_error` без паник.
- **Frontend без сборщика:** обычные `<script>` и глобальные объекты (`WeatherFormat`, `apiGet`), Chart.js подключается по CDN с `defer` и необязателен.
- **Без БД и авторизации:** каталог городов фиксирован в коде; запуск только на localhost.

## Проверка соответствия

Структура каталогов и имена файлов в этом документе совпадают с репозиторием;
эндпоинты и поля JSON — с `docs/api-contract.md` и `README.md`.
