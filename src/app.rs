use std::path::PathBuf;

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::HeaderValue,
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use serde::Serialize;
use tower_http::services::ServeDir;

use crate::{
    auth::{self, AuthState},
    job_api::{self, JobApi},
};

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn security_headers(request: axum::extract::Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert("cache-control", HeaderValue::from_static("no-store"));
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        ),
    );

    response
}

pub fn router(auth_state: AuthState, web_dir: PathBuf) -> Router {
    build_router(auth_state, web_dir, None)
}

pub fn router_with_jobs(auth_state: AuthState, web_dir: PathBuf, jobs: JobApi) -> Router {
    build_router(auth_state, web_dir, Some(jobs))
}

fn build_router(auth_state: AuthState, web_dir: PathBuf, jobs: Option<JobApi>) -> Router {
    let mut api = auth::router(auth_state.clone());
    if let Some(jobs) = jobs {
        api = api.merge(
            job_api::routes(jobs).route_layer(middleware::from_fn_with_state(
                auth_state,
                auth::require_auth,
            )),
        );
    }
    Router::new()
        .route("/health", get(health))
        .nest("/api", api)
        .fallback_service(ServeDir::new(web_dir).append_index_html_on_directories(true))
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::from_fn(security_headers))
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use rand::rngs::OsRng;
    use tower::ServiceExt;

    fn test_auth_state() -> AuthState {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(b"correct horse battery staple", &salt)
            .expect("test password hash")
            .to_string();

        AuthState::new(password_hash, &"ab".repeat(32), false).expect("test auth state")
    }

    #[tokio::test]
    async fn job_routes_require_authentication() -> anyhow::Result<()> {
        let directory = tempfile::tempdir()?;
        let database = crate::db::initialize(directory.path())?;
        let app = router_with_jobs(
            test_auth_state(),
            PathBuf::from("web/dist"),
            JobApi::new(
                database,
                directory.path().to_path_buf(),
                crate::coordinator::WorkerStatus::new(false),
            ),
        );
        for (method, uri) in [
            ("GET", "/api/jobs"),
            ("GET", "/api/jobs/events"),
            ("POST", "/api/jobs"),
            ("POST", "/api/jobs/1/cancel"),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(uri)
                        .body(Body::empty())?,
                )
                .await?;
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        Ok(())
    }

    #[tokio::test]
    async fn health_is_public_and_has_security_headers() {
        let app = router(test_auth_state(), PathBuf::from("web/dist"));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("health request"),
            )
            .await
            .expect("health response");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get("x-content-type-options").unwrap(),
            "nosniff"
        );
    }

    #[tokio::test]
    async fn serves_static_index_file() {
        let directory = tempfile::tempdir().expect("temporary web directory");
        std::fs::write(
            directory.path().join("index.html"),
            "<!doctype html><title>ANVIL static shell</title>",
        )
        .expect("write static index");

        let app = router(test_auth_state(), directory.path().to_path_buf());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("static index request"),
            )
            .await
            .expect("static index response");

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024)
            .await
            .expect("static index body");
        assert!(String::from_utf8_lossy(&body).contains("ANVIL static shell"));
    }

    #[tokio::test]
    async fn protected_session_rejects_anonymous_requests() {
        let app = router(test_auth_state(), PathBuf::from("web/dist"));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/session")
                    .body(Body::empty())
                    .expect("session request"),
            )
            .await
            .expect("session response");

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn login_cookie_grants_access_to_session_endpoint() {
        let app = router(test_auth_state(), PathBuf::from("web/dist"));
        let login_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"password":"correct horse battery staple"}"#))
                    .expect("login request"),
            )
            .await
            .expect("login response");

        assert_eq!(login_response.status(), StatusCode::NO_CONTENT);
        let cookie = login_response
            .headers()
            .get(header::SET_COOKIE)
            .expect("session cookie")
            .to_str()
            .expect("cookie header")
            .split(';')
            .next()
            .expect("cookie pair")
            .to_owned();

        let session_response = app
            .oneshot(
                Request::builder()
                    .uri("/api/session")
                    .header(header::COOKIE, cookie)
                    .body(Body::empty())
                    .expect("authenticated session request"),
            )
            .await
            .expect("authenticated session response");

        assert_eq!(session_response.status(), StatusCode::OK);
        let body = to_bytes(session_response.into_body(), 1024)
            .await
            .expect("session response body");
        let payload: serde_json::Value =
            serde_json::from_slice(&body).expect("session response JSON");
        assert!(payload["authenticated"].as_bool().unwrap_or(false));
        assert_eq!(payload["application"], "ANVIL");
    }

    #[tokio::test]
    async fn incorrect_password_does_not_create_a_session() {
        let app = router(test_auth_state(), PathBuf::from("web/dist"));
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"password":"not the password"}"#))
                    .expect("login request"),
            )
            .await
            .expect("login response");

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(response.headers().get(header::SET_COOKIE).is_none());
    }
}
