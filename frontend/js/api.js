(function (global) {
  'use strict';

  /**
   * Обёртка над fetch: таймаут через AbortController и разбор ошибок backend
   * по контракту {"error": {"code", "message"}}.
   * Всегда возвращает { ok, data } или { ok: false, status, code, message }.
   */
  function apiGet(path, options) {
    var timeoutMs = (options && options.timeoutMs) || 15000;
    var controller = new AbortController();
    var timer = setTimeout(function () { controller.abort(); }, timeoutMs);

    return fetch(path, { signal: controller.signal })
      .then(function (response) {
        clearTimeout(timer);
        if (response.ok) {
          return response.json().then(function (data) {
            return { ok: true, data: data };
          });
        }
        return response
          .json()
          .catch(function () { return null; })
          .then(function (body) {
            var err = (body && body.error) || {};
            return {
              ok: false,
              status: response.status,
              code: err.code || 'http_error',
              message: err.message || ('HTTP ' + response.status)
            };
          });
      })
      .catch(function (error) {
        clearTimeout(timer);
        var aborted = error && error.name === 'AbortError';
        return {
          ok: false,
          status: 0,
          code: aborted ? 'timeout' : 'network_error',
          message: aborted ? 'Превышено время ожидания ответа сервера' : 'Не удалось связаться с сервером'
        };
      });
  }

  global.apiGet = apiGet;
})(window);
