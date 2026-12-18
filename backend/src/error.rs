use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

/// Единый тип ошибок API. Сериализуется в формат контракта:
/// `{"error": {"code": "...", "message": "..."}}`.
#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    RouteNotFound(String),
    Upstream(String),
    Internal(String),
}

impl AppError {
    pub fn status(&self) -> StatusCode {
        match self {
            AppError::NotFound(_) | AppError::RouteNotFound(_) => StatusCode::NOT_FOUND,
            AppError::Upstream(_) => StatusCode::BAD_GATEWAY,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            AppError::NotFound(_) => "city_not_found",
            AppError::RouteNotFound(_) => "not_found",
            AppError::Upstream(_) => "upstream_error",
            AppError::Internal(_) => "internal_error",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            AppError::NotFound(m)
            | AppError::RouteNotFound(m)
            | AppError::Upstream(m)
            | AppError::Internal(m) => m,
        }
    }

    pub fn body(&self) -> Value {
        json!({ "error": { "code": self.code(), "message": self.message() } })
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            AppError::NotFound(message) | AppError::RouteNotFound(message) => {
                tracing::warn!(code = self.code(), status = 404, "{message}");
            }
            AppError::Upstream(message) => {
                tracing::error!(code = self.code(), status = 502, "{message}");
            }
            AppError::Internal(message) => {
                tracing::error!(code = self.code(), status = 500, "{message}");
            }
        }
        (self.status(), Json(self.body())).into_response()
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code(), self.message())
    }
}

impl std::error::Error for AppError {}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        AppError::Upstream(format!("Ошибка запроса к Open-Meteo: {err}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;

    async fn check(err: AppError, status: StatusCode, code: &str, message: &str) {
        let resp = err.into_response();
        assert_eq!(resp.status(), status);
        let ct = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(ct.starts_with("application/json"), "content-type: {ct}");
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["error"]["code"], code);
        assert_eq!(v["error"]["message"], message);
    }

    #[tokio::test]
    async fn not_found_is_404_json() {
        check(AppError::NotFound("Город не найден".into()), StatusCode::NOT_FOUND, "city_not_found", "Город не найден").await;
    }

    #[tokio::test]
    async fn route_not_found_is_404_json() {
        check(AppError::RouteNotFound("Маршрут не найден".into()), StatusCode::NOT_FOUND, "not_found", "Маршрут не найден").await;
    }

    #[tokio::test]
    async fn upstream_is_502_json() {
        check(AppError::Upstream("Сервис недоступен".into()), StatusCode::BAD_GATEWAY, "upstream_error", "Сервис недоступен").await;
    }

    #[tokio::test]
    async fn internal_is_500_json() {
        check(AppError::Internal("Внутренняя ошибка".into()), StatusCode::INTERNAL_SERVER_ERROR, "internal_error", "Внутренняя ошибка").await;
    }
}
