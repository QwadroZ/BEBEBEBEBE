(function () {
  'use strict';

  var WEEKDAYS = ['Вс', 'Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб'];
  var chartInstance = null;

  function dayLabel(dateStr) {
    var parts = String(dateStr).split('-');
    var d = new Date(Number(parts[0]), Number(parts[1]) - 1, Number(parts[2]));
    var dd = String(d.getDate()).padStart(2, '0');
    var mm = String(d.getMonth() + 1).padStart(2, '0');
    return WEEKDAYS[d.getDay()] + ', ' + dd + '.' + mm;
  }

  function renderTemperatureChart(daily, canvas) {
    if (!window.Chart || !canvas) {
      return;
    }
    if (chartInstance) {
      chartInstance.destroy();
      chartInstance = null;
    }
    chartInstance = new window.Chart(canvas.getContext('2d'), {
      type: 'line',
      data: {
        labels: daily.map(function (d) { return dayLabel(d.date); }),
        datasets: [
          {
            label: 'Дневной максимум, °C',
            data: daily.map(function (d) { return d.temperature_max; }),
            borderColor: '#b45309',
            backgroundColor: 'rgba(180, 83, 9, 0.12)',
            tension: 0.3
          },
          {
            label: 'Ночной минимум, °C',
            data: daily.map(function (d) { return d.temperature_min; }),
            borderColor: '#1d4ed8',
            backgroundColor: 'rgba(29, 78, 216, 0.12)',
            tension: 0.3
          }
        ]
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        plugins: {
          legend: { labels: { color: '#1b2330' } }
        },
        scales: {
          y: { title: { display: true, text: 'Температура, °C' } }
        }
      }
    });
  }

  function tryRender(daily) {
    var section = document.getElementById('chart-section');
    var canvas = document.getElementById('temperature-chart');
    if (!window.Chart) {
      if (section) {
        section.hidden = true;
      }
      return;
    }
    if (daily && daily.length && canvas) {
      if (section) {
        section.hidden = false;
      }
      renderTemperatureChart(daily, canvas);
    }
  }

  document.addEventListener('forecast:loaded', function (event) {
    var daily = event.detail && event.detail.daily;
    tryRender(daily);
  });

  // Если chart.js (CDN с defer) загрузился после forecast.js — используем сохранённые данные.
  if (window.__lastForecast) {
    tryRender(window.__lastForecast.daily);
  }

  // CDN-скрипт Chart.js подключается с defer и может выполниться после chart.js:
  // на событие load библиотека уже загружена — дорисовываем график по сохранённым данным.
  window.addEventListener('load', function () {
    if (window.__lastForecast) {
      tryRender(window.__lastForecast.daily);
    }
  });
})();
