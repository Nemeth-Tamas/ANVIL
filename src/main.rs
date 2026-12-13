use std::{env, path::PathBuf, sync::atomic::Ordering};

use anvil::{app, config::Settings, coordinator, db, job_api::JobApi};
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
    let _owner = coordinator::lock_owner(&settings.data_dir)?;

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

    let socket = env::var_os("ANVIL_WORKER_SOCKET").map(PathBuf::from);
    let status = coordinator::WorkerStatus::new(socket.is_some());
    let supervisor = socket
        .map(|socket| {
            coordinator::start(
                database_path.clone(),
                settings.data_dir.clone(),
                socket,
                status.clone(),
            )
        })
        .transpose()?;
    let stop = supervisor.as_ref().map(|handle| handle.stop.clone());
    let jobs = JobApi::new(database_path, settings.data_dir, status);
    let result = axum::serve(
        listener,
        app::router_with_jobs(settings.auth, settings.web_dir, jobs),
    )
    .with_graceful_shutdown(async move {
        shutdown_signal().await;
        if let Some(stop) = stop {
            stop.store(true, Ordering::Release);
        }
    })
    .await;
    if let Some(supervisor) = supervisor {
        supervisor.shutdown()?;
    }
    result.context("serving ANVIL HTTP application")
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
