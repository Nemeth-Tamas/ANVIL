use std::env;

use anvil::{app, config::Settings, db};
use anyhow::{Context, Result, bail};
use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use rand::rngs::OsRng;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let mut arguments = env::args().skip(1);
    if let Some(command) = arguments.next() {
        if command == "hash-password" {
            if arguments.next().is_some() {
                bail!("hash-password does not accept arguments");
            }
            return hash_password();
        }
        bail!("unknown command: {command}");
    }

    let settings = Settings::from_env()?;
    let database_path = db::initialize(&settings.data_dir)?;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let listener = TcpListener::bind(settings.bind)
        .await
        .with_context(|| format!("binding ANVIL to {}", settings.bind))?;

    tracing::info!(
        address = %settings.bind,
        database = %database_path.display(),
        "ANVIL application listening"
    );

    axum::serve(listener, app::router(settings.auth, settings.web_dir))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("serving ANVIL HTTP application")?;

    Ok(())
}

fn hash_password() -> Result<()> {
    let password = rpassword::prompt_password("ANVIL password (minimum 16 characters): ")?;
    let confirmation = rpassword::prompt_password("Confirm password: ")?;

    if password != confirmation {
        bail!("passwords do not match");
    }
    if password.len() < 16 {
        bail!("password must contain at least 16 bytes");
    }
    if password.len() > 1024 {
        bail!("password must contain at most 1024 bytes");
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|error| anyhow::anyhow!("failed to hash password: {error}"))?;
    println!("{hash}");
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate()).expect("installing SIGTERM handler");
        tokio::select! {
            result = tokio::signal::ctrl_c() => {
                if let Err(error) = result {
                    tracing::warn!(%error, "failed to listen for Ctrl-C");
                }
            }
            _ = terminate.recv() => {}
        }
    }

    #[cfg(not(unix))]
    {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "failed to listen for Ctrl-C");
        }
    }

    tracing::info!("shutdown signal received");
}
