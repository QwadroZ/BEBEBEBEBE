(function (global) {
  'use strict';

  var WEEKDAYS = ['Вс', 'Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб'];

  function isNil(value) {
    return value === null || value === undefined || (typeof value === 'number' && isNaN(value));
  }

  function formatTemperature(value) {
    if (isNil(value)) { return '—'; }
    return Math.round(Number(value)) + '°C';
  }

  function formatWind(value) {
    if (isNil(value)) { return '—'; }
    return Number(value).toFixed(1) + ' м/с';
  }

  function formatPressure(value) {
    if (isNil(value)) { return '—'; }
    return Math.round(Number(value)) + ' мм рт. ст.';
  }

  function formatHumidity(value) {
    if (isNil(value)) { return '—'; }
    return Math.round(Number(value)) + '%';
  }

  // YYYY-MM-DD → Date без сдвига часового пояса.
  function parseDate(dateStr) {
    var parts = String(dateStr).split('-');
    return new Date(Number(parts[0]), Number(parts[1]) - 1, Number(parts[2]));
  }

  function formatDayLabel(dateStr) {
    if (!dateStr) { return '—'; }
    var d = parseDate(dateStr);
    var dd = String(d.getDate()).padStart(2, '0');
    var mm = String(d.getMonth() + 1).padStart(2, '0');
    return WEEKDAYS[d.getDay()] + ', ' + dd + '.' + mm;
  }

  function formatDate(dateStr) {
    if (!dateStr) { return '—'; }
    var d = parseDate(dateStr);
    var dd = String(d.getDate()).padStart(2, '0');
    var mm = String(d.getMonth() + 1).padStart(2, '0');
    return dd + '.' + mm + '.' + d.getFullYear();
  }

  global.WeatherFormat = {
    formatTemperature: formatTemperature,
    formatWind: formatWind,
    formatPressure: formatPressure,
    formatHumidity: formatHumidity,
    formatDayLabel: formatDayLabel,
    formatDate: formatDate
  };
})(window);
