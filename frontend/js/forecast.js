(function () {
  'use strict';

  var fmt = window.WeatherFormat;
  var errorEl = document.getElementById('error');
  var statusEl = document.getElementById('status');

  function byId(id) { return document.getElementById(id); }

  function clearForecast() {
    byId('city-name').textContent = '—';
    byId('city-country').textContent = '';
    byId('weather-icon').textContent = '';
    byId('weather-text').textContent = '';
    byId('current-temp').textContent = '—';
    byId('current-feels').textContent = '';
    byId('wind').textContent = '—';
    byId('humidity').textContent = '—';
    byId('pressure').textContent = '—';
    byId('daily-forecast').textContent = '';
  }

  function showError(message, withRetry) {
    if (statusEl) { statusEl.hidden = true; }
    errorEl.textContent = '';
    var text = document.createElement('span');
    text.textContent = message;
    errorEl.appendChild(text);
    if (withRetry) {
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'btn-primary btn-small';
      btn.textContent = 'Повторить';
      btn.addEventListener('click', loadForecast);
      errorEl.appendChild(btn);
    } else {
      var link = document.createElement('a');
      link.href = 'cities.html';
      link.textContent = 'К списку городов';
      errorEl.appendChild(link);
    }
    errorEl.hidden = false;
  }

  function errorMessage(result) {
    if (result.code === 'city_not_found' || result.status === 404) {
      return 'Город не найден. Вернитесь к списку городов и выберите другой.';
    }
    if (result.code === 'upstream_error' || result.status === 502) {
      return 'Сервис погоды временно недоступен. Попробуйте позже.';
    }
    if (result.code === 'internal_error' || result.status === 500) {
      return 'Внутренняя ошибка сервера. Попробуйте позже.';
    }
    if (result.code === 'timeout') {
      return 'Сервер долго не отвечает. Попробуйте ещё раз.';
    }
    return 'Не удалось связаться с сервером. Проверьте, что backend запущен, и попробуйте ещё раз.';
  }

  function fillCurrent(data) {
    var cur = data.current;
    byId('city-name').textContent = data.city.name;
    byId('city-country').textContent = data.city.country;
    byId('weather-icon').textContent = cur.weather_icon;
    byId('weather-text').textContent = cur.weather_text;
    byId('current-temp').textContent = fmt.formatTemperature(cur.temperature);
    byId('current-feels').textContent = 'Ощущается как ' + fmt.formatTemperature(cur.apparent_temperature);
    byId('wind').textContent = fmt.formatWind(cur.wind_speed);
    byId('humidity').textContent = fmt.formatHumidity(cur.humidity);
    byId('pressure').textContent = fmt.formatPressure(cur.pressure_mmhg);
  }

  function fillDaily(daily) {
    var list = byId('daily-forecast');
    list.textContent = '';
    daily.forEach(function (day) {
      var row = document.createElement('li');
      row.className = 'daily-row';

      var dayEl = document.createElement('span');
      dayEl.className = 'daily-day';
      dayEl.textContent = fmt.formatDayLabel(day.date);

      var maxEl = document.createElement('span');
      maxEl.className = 'daily-max';
      maxEl.textContent = fmt.formatTemperature(day.temperature_max);

      var minEl = document.createElement('span');
      minEl.className = 'daily-min';
      minEl.textContent = fmt.formatTemperature(day.temperature_min);

      row.appendChild(dayEl);
      row.appendChild(maxEl);
      row.appendChild(minEl);
      list.appendChild(row);
    });
  }

  function loadForecast() {
    var id = new URLSearchParams(window.location.search).get('id');
    errorEl.hidden = true;
    clearForecast();
    if (statusEl) {
      statusEl.textContent = 'Загружаем прогноз…';
      statusEl.hidden = false;
    }
    if (!id) {
      showError('Город не выбран. Вернитесь к списку городов и выберите город.', false);
      return;
    }
    window.apiGet('/api/weather/' + encodeURIComponent(id)).then(function (result) {
      if (!result.ok) {
        var notFound = result.status === 404 || result.code === 'city_not_found';
        showError(errorMessage(result), !notFound);
        return;
      }
      if (statusEl) { statusEl.hidden = true; }
      fillCurrent(result.data);
      fillDaily(result.data.daily);
      window.__lastForecast = result.data;
      document.dispatchEvent(new CustomEvent('forecast:loaded', { detail: { city: result.data.city, daily: result.data.daily } }));
    });
  }

  loadForecast();
})();
