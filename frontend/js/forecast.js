(function () {
  'use strict';

  var fmt = window.WeatherFormat;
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
    if (statusEl) {
      statusEl.textContent = 'Загружаем прогноз…';
      statusEl.hidden = false;
    }
    if (!id) {
      showError('Город не выбран. Вернитесь к списку городов и выберите город.', false);
      return;
    }
    fetch('/api/weather/' + encodeURIComponent(id))
      .then(function (response) {
        if (response.status === 404) {
          var err = new Error('not found');
          err.notFound = true;
          throw err;
        }
        if (!response.ok) {
          throw new Error('HTTP ' + response.status);
        }
        return response.json();
      })
      .then(function (data) {
        if (statusEl) { statusEl.hidden = true; }
        fillCurrent(data);
        fillDaily(data.daily);
        window.__lastForecast = data;
        document.dispatchEvent(new CustomEvent('forecast:loaded', { detail: { city: data.city, daily: data.daily } }));
      })
      .catch(function (err) {
        if (err && err.notFound) {
          showError('Город не найден. Вернитесь к списку городов и выберите другой.', false);
        } else {
          showError('Не удалось загрузить прогноз. Проверьте соединение и попробуйте ещё раз.', true);
        }
      });
  }

  loadForecast();
})();
