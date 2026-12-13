use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    Json, Router,
    extract::{Request, State},
    http::{
        HeaderValue, StatusCode,
        header::{COOKIE, RETRY_AFTER, SET_COOKIE},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use rand::{RngCore, rngs::OsRng};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tokio::sync::Mutex;

type HmacSha256 = Hmac<Sha256>;

const COOKIE_NAME: &str = "anvil_session";
const SESSION_TTL_SECONDS: u64 = 8 * 60 * 60;
const LOGIN_WINDOW: Duration = Duration::from_secs(60);
const MAX_LOGIN_ATTEMPTS: usize = 10;

#[derive(Clone)]
pub struct AuthState {
    password_hash: Arc<String>,
    session_key: Arc<[u8; 32]>,
    cookie_secure: bool,
    login_attempts: Arc<Mutex<VecDeque<Instant>>>,
}

impl AuthState {
    pub fn new(password_hash: String, session_key_hex: &str, cookie_secure: bool) -> Result<Self> {
        let parsed = PasswordHash::new(&password_hash)
            .map_err(|error| anyhow::anyhow!("invalid ANVIL_PASSWORD_HASH: {error}"))?;
        if parsed.algorithm.as_str() != "argon2id" {
            bail!("ANVIL_PASSWORD_HASH must use Argon2id");
        }

        let decoded_key =
            hex::decode(session_key_hex).context("session key must be hexadecimal")?;
        let session_key: [u8; 32] = decoded_key
            .try_into()
            .map_err(|_| anyhow::anyhow!("ANVIL_SESSION_KEY_HEX must contain exactly 32 bytes"))?;

        Ok(Self {
            password_hash: Arc::new(password_hash),
            session_key: Arc::new(session_key),
            cookie_secure,
            login_attempts: Arc::new(Mutex::new(VecDeque::new())),
        })
    }

    fn verify_password(&self, password: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(self.password_hash.as_str()) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    }

    fn issue_session(&self) -> String {
        let expires_at = unix_time() + SESSION_TTL_SECONDS;
        let mut nonce = [0_u8; 16];
        OsRng.fill_bytes(&mut nonce);
        let payload = format!("{expires_at}.{}", hex::encode(nonce));

        let mut mac = HmacSha256::new_from_slice(self.session_key.as_ref())
            .expect("a 32-byte HMAC key is valid");
        mac.update(payload.as_bytes());

        format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(payload.as_bytes()),
            URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
        )
    }

    fn verify_session(&self, token: &str) -> bool {
        let Some((encoded_payload, encoded_signature)) = token.split_once('.') else {
            return false;
        };
        let Ok(payload_bytes) = URL_SAFE_NO_PAD.decode(encoded_payload) else {
            return false;
        };
        let Ok(payload) = std::str::from_utf8(&payload_bytes) else {
            return false;
        };
        let Some((expires_at, nonce)) = payload.split_once('.') else {
            return false;
        };
        if nonce.len() != 32 || !nonce.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return false;
        }
        let Ok(expires_at) = expires_at.parse::<u64>() else {
            return false;
        };
        let now = unix_time();
        if expires_at <= now || expires_at > now + SESSION_TTL_SECONDS + 60 {
            return false;
        }

        let Ok(signature) = URL_SAFE_NO_PAD.decode(encoded_signature) else {
            return false;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(self.session_key.as_ref()) else {
            return false;
        };
        mac.update(&payload_bytes);
        mac.verify_slice(&signature).is_ok()
    }

    async fn allow_login_attempt(&self) -> bool {
        let now = Instant::now();
        let mut attempts = self.login_attempts.lock().await;

        while attempts
            .front()
            .is_some_and(|attempt| now.duration_since(*attempt) >= LOGIN_WINDOW)
        {
            attempts.pop_front();
        }

        if attempts.len() >= MAX_LOGIN_ATTEMPTS {
            return false;
        }

        attempts.push_back(now);
        true
    }
}

fn unix_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn session_cookie(headers: &axum::http::HeaderMap) -> Option<String> {
    let cookie_header = headers.get(COOKIE)?.to_str().ok()?;
    let prefix = format!("{COOKIE_NAME}=");
    cookie_header
        .split(';')
        .find_map(|part| part.trim().strip_prefix(&prefix).map(str::to_owned))
}

#[derive(Deserialize)]
struct LoginRequest {
    password: String,
}

#[derive(Serialize)]
struct SessionResponse {
    authenticated: bool,
    application: &'static str,
    version: &'static str,
}

async fn login(State(state): State<AuthState>, Json(body): Json<LoginRequest>) -> Response {
    if body.password.len() > 1024 {
        return StatusCode::BAD_REQUEST.into_response();
    }

    if !state.allow_login_attempt().await {
        let mut response = StatusCode::TOO_MANY_REQUESTS.into_response();
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from_static("60"));
        return response;
    }

    if !state.verify_password(&body.password) {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let token = state.issue_session();
    let secure = if state.cookie_secure { "; Secure" } else { "" };
    let cookie = format!(
        "{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={SESSION_TTL_SECONDS}{secure}"
    );

    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).expect("generated cookie is a valid header"),
    );
    response
}

async fn logout(State(state): State<AuthState>) -> Response {
    let secure = if state.cookie_secure { "; Secure" } else { "" };
    let cookie = format!("{COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0{secure}");

    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).expect("logout cookie is a valid header"),
    );
    response
}

async fn session() -> Json<SessionResponse> {
    Json(SessionResponse {
        authenticated: true,
        application: "ANVIL",
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub(crate) async fn require_auth(
    State(state): State<AuthState>,
    request: Request,
    next: Next,
) -> Response {
    let authorized =
        session_cookie(request.headers()).is_some_and(|token| state.verify_session(&token));

    if authorized {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

pub fn router(state: AuthState) -> Router {
    let public_routes = Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .with_state(state.clone());

    let protected_routes = Router::new()
        .route("/session", get(session))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .with_state(state);

    public_routes.merge(protected_routes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::{PasswordHasher, password_hash::SaltString};

    #[test]
    fn rejects_non_argon2id_password_hashes() {
        let result = AuthState::new(
            "$2b$12$not-an-argon2-hash".to_owned(),
            &"ab".repeat(32),
            false,
        );
        assert!(result.is_err());
    }

    #[test]
    fn rejects_short_session_keys() {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(b"test password for ANVIL", &salt)
            .expect("test password hash")
            .to_string();
        let result = AuthState::new(password_hash, "abcd", false);
        assert!(result.is_err());
    }
}
