use axum::{routing::get, Json, Router};
use serde::Serialize;
use tower_http::cors::CorsLayer;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

#[derive(Serialize)]
struct TodoResponse {
    id: String,
    title: String,
    completed: bool,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "axum-react-backend",
    })
}

async fn list_todos() -> Json<Vec<TodoResponse>> {
    Json(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        extract::Request,
        http::StatusCode,
    };
    use serde_json::Value;
    use tower::util::ServiceExt;

    #[tokio::test]
    async fn health_returns_ok_payload() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .method("GET")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should respond");

        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");

        let json: Value = serde_json::from_slice(&body).expect("body should be valid json");
        assert_eq!(json["status"], "ok");
        assert_eq!(json["service"], "axum-react-backend");
    }

    #[tokio::test]
    async fn list_todos_returns_empty_array_initially() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/todos")
                    .method("GET")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should respond");

        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");

        let json: Value = serde_json::from_slice(&body).expect("body should be valid json");
        assert_eq!(json, Value::Array(vec![]));
    }
}

pub fn app() -> Router {
    Router::new()
    .route("/health", get(health))
    .route("/api/todos", get(list_todos))
    .layer(CorsLayer::permissive())
}