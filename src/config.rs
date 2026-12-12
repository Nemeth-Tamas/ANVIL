use std::{env, net::SocketAddr, path::PathBuf};

use anyhow::{Context, Result};

use crate::auth::AuthState;

pub struct Settings {
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub web_dir: PathBuf,
    pub auth: AuthState,
}

impl Settings {
    pub fn from_env() -> Result<Self> {
        let bind = env::var("ANVIL_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
            .parse::<SocketAddr>()
            .context("ANVIL_BIND must be a socket address")?;

        let data_dir = env::var_os("ANVIL_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("./data"));

        let web_dir = env::var_os("ANVIL_WEB_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("./web/dist"));

        let password_hash =
            env::var("ANVIL_PASSWORD_HASH").context("ANVIL_PASSWORD_HASH is required")?;
        let session_key =
            env::var("ANVIL_SESSION_KEY_HEX").context("ANVIL_SESSION_KEY_HEX is required")?;

        let cookie_secure = match env::var("ANVIL_COOKIE_SECURE") {
            Ok(value) => value
                .parse::<bool>()
                .context("ANVIL_COOKIE_SECURE must be true or false")?,
            Err(env::VarError::NotPresent) => true,
            Err(error) => return Err(error.into()),
        };

        let auth = AuthState::new(password_hash, &session_key, cookie_secure)?;

        Ok(Self {
            bind,
            data_dir,
            web_dir,
            auth,
        })
    }
}
