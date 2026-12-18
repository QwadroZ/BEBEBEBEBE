(function () {
  'use strict';

  var grid = document.getElementById('cities-grid');
  var statusEl = document.getElementById('status');
  var errorEl = document.getElementById('error');
  var errorText = document.getElementById('error-text');
  var retryBtn = document.getElementById('retry-btn');
  var fmt = window.WeatherFormat;

  function showLoading() {
    statusEl.textContent = 'Загружаем погоду…';
    statusEl.hidden = false;
    errorEl.hidden = true;
  }

  function showError(message) {
    statusEl.hidden = true;
    errorText.textContent = message;
    errorEl.hidden = false;
  }

  function errorMessage(result) {
    if (result.code === 'upstream_error' || result.status === 502) {
      return 'Сервис погоды временно недоступен. Попробуйте позже.';
    }
    if (result.code === 'network_error') {
      return 'Не удалось связаться с сервером. Проверьте, что backend запущен, и попробуйте ещё раз.';
    }
    if (result.code === 'timeout') {
      return 'Сервер долго не отвечает. Попробуйте ещё раз.';
    }
    return 'Не удалось загрузить список городов. Попробуйте ещё раз.';
  }

  function renderCities(cities) {
    grid.textContent = '';
    cities.forEach(function (city) {
      var card = document.createElement('a');
      card.className = 'city-card';
      card.href = 'forecast.html?id=' + encodeURIComponent(city.id);
      card.setAttribute('aria-label', city.name + ', ' + fmt.formatTemperature(city.temperature) + ', ' + city.weather_text + ' — открыть прогноз');

      var name = document.createElement('span');
      name.className = 'city-card__name';
      name.textContent = city.name;

      var temp = document.createElement('span');
      temp.className = 'city-card__temp';
      temp.textContent = fmt.formatTemperature(city.temperature);

      var weather = document.createElement('span');
      weather.className = 'city-card__weather';
      var icon = document.createElement('span');
      icon.className = 'city-card__icon';
      icon.setAttribute('aria-hidden', 'true');
      icon.textContent = city.weather_icon;
      weather.appendChild(icon);
      weather.appendChild(document.createTextNode(' ' + city.weather_text));

      card.appendChild(name);
      card.appendChild(temp);
      card.appendChild(weather);
      grid.appendChild(card);
    });
  }

  function loadCities() {
    showLoading();
    window.apiGet('/api/cities').then(function (result) {
      if (!result.ok) {
        showError(errorMessage(result));
        return;
      }
      renderCities(result.data);
      statusEl.hidden = true;
    });
  }

  retryBtn.addEventListener('click', loadCities);
  loadCities();
})();
