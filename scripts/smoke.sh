#!/usr/bin/env bash
# Smoke-проверка API на запущенном backend.
# Использование: bash scripts/smoke.sh [BASE_URL]
# По умолчанию BASE_URL=http://127.0.0.1:3000 (можно задать переменной окружения BASE_URL).
# Требования: bash, curl, python3 (или python).
set -uo pipefail

BASE_URL="${1:-${BASE_URL:-http://127.0.0.1:3000}}"
BASE_URL="${BASE_URL%/}"

PYTHON="python3"
command -v python3 >/dev/null 2>&1 || PYTHON="python"

PASS=0
FAIL=0

check() {
  local name="$1" path="$2" expected="$3" pycheck="$4"
  local raw code body
  raw="$(curl -s -m 20 -w $'\n%{http_code}' "$BASE_URL$path")"
  code="${raw##*$'\n'}"
  body="${raw%$'\n'*}"
  if [ "$code" != "$expected" ]; then
    echo "FAIL $name: HTTP $code (ожидался $expected)"
    FAIL=$((FAIL + 1))
    return
  fi
  if printf '%s' "$body" | "$PYTHON" -c 'import json, sys; body = json.load(sys.stdin); exec(sys.argv[1])' "$pycheck"
  then
    echo "OK   $name"
    PASS=$((PASS + 1))
  else
    echo "FAIL $name: проверка тела ответа не прошла"
    FAIL=$((FAIL + 1))
  fi
}

check "GET /api/health" "/api/health" 200 '
assert body == {"status": "ok"}, body
'

check "GET /api/cities" "/api/cities" 200 '
assert isinstance(body, list) and len(body) == 6, len(body) if isinstance(body, list) else body
for city in body:
    for key in ("id", "name", "country", "temperature", "weather_code", "weather_text", "weather_icon"):
        assert key in city, "нет поля " + key
    assert isinstance(city["temperature"], (int, float)), "temperature"
    assert isinstance(city["weather_code"], int), "weather_code"
    assert isinstance(city["weather_text"], str) and city["weather_text"], "weather_text"
    assert isinstance(city["weather_icon"], str) and city["weather_icon"], "weather_icon"
'

check "GET /api/weather/moscow" "/api/weather/moscow" 200 '
assert body["city"]["name"] == "Москва", body["city"]
assert body["city"]["country"] == "Россия", body["city"]
cur = body["current"]
for key in ("temperature", "apparent_temperature", "weather_code", "weather_text", "weather_icon", "wind_speed", "humidity", "pressure_mmhg"):
    assert key in cur, "нет поля current." + key
assert 700 <= cur["pressure_mmhg"] <= 800, cur["pressure_mmhg"]
assert cur["wind_speed"] >= 0, cur["wind_speed"]
assert 0 <= cur["humidity"] <= 100, cur["humidity"]
daily = body["daily"]
assert 3 <= len(daily) <= 5, len(daily)
for day in daily:
    for key in ("date", "temperature_max", "temperature_min"):
        assert key in day, "нет поля daily." + key
'

check "GET /api/weather/unknown" "/api/weather/unknown" 404 '
assert body["error"]["code"] == "city_not_found", body
'

check "GET /api/unknown" "/api/unknown" 404 '
assert body["error"]["code"] == "not_found", body
'

echo "Итого: OK=$PASS FAIL=$FAIL"
if [ "$FAIL" -ne 0 ]; then
  exit 1
fi
exit 0
