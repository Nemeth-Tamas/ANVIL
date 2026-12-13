//! Authenticated synthetic job controls and bounded progress streams.

use std::{convert::Infallible, path::PathBuf, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{
        IntoResponse, Response,
        sse::{Event, Sse},
    },
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::{
    admission,
    coordinator::WorkerStatus,
    jobs::{Job, JobStore},
};

#[derive(Clone)]
pub struct JobApi {
    database: PathBuf,
    data_dir: PathBuf,
    worker: WorkerStatus,
    requests: Arc<Semaphore>,
    streams: Arc<Semaphore>,
}

impl JobApi {
    pub fn new(database: PathBuf, data_dir: PathBuf, worker: WorkerStatus) -> Self {
        Self {
            database,
            data_dir,
            worker,
            requests: Arc::new(Semaphore::new(8)),
            streams: Arc::new(Semaphore::new(4)),
        }
    }
}

struct ApiError(StatusCode, &'static str);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

fn internal(error: impl std::fmt::Display) -> ApiError {
    tracing::warn!(%error, "job API operation failed");
    ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Job state unavailable")
}

fn busy() -> ApiError {
    ApiError(StatusCode::SERVICE_UNAVAILABLE, "Job API busy")
}

async fn db<T: Send + 'static>(
    state: JobApi,
    operation: impl FnOnce(&JobStore) -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    let permit = state
        .requests
        .clone()
        .try_acquire_owned()
        .map_err(|_| busy())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let store = JobStore::open(&state.database).map_err(internal)?;
        operation(&store)
    })
    .await
    .map_err(internal)?
}

#[derive(Serialize)]
struct Snapshot {
    worker: &'static str,
    jobs: Vec<Job>,
}

async fn snapshot(state: JobApi) -> Result<Snapshot, ApiError> {
    let worker = state.worker.clone();
    db(state, move |store| {
        Ok(Snapshot {
            worker: worker.label(),
            jobs: store.list().map_err(internal)?,
        })
    })
    .await
}

async fn list(State(state): State<JobApi>) -> Result<Json<Snapshot>, ApiError> {
    Ok(Json(snapshot(state).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

async fn enqueue(
    State(state): State<JobApi>,
    Json(_body): Json<Empty>,
) -> Result<impl IntoResponse, ApiError> {
    if !state.worker.accepting() {
        return Err(ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "Isolated worker not ready",
        ));
    }
    let data_dir = state.data_dir.clone();
    let id = db(state, move |store| {
        admission::admit(&data_dir).map_err(|_| {
            ApiError(
                StatusCode::SERVICE_UNAVAILABLE,
                "Insufficient host resources or capacity unavailable",
            )
        })?;
        store
            .try_enqueue_synthetic()
            .map_err(internal)?
            .ok_or(ApiError(
                StatusCode::CONFLICT,
                "Queue is full (20 outstanding jobs)",
            ))
    })
    .await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

async fn cancel(
    State(state): State<JobApi>,
    Path(id): Path<i64>,
    Json(_body): Json<Empty>,
) -> Result<StatusCode, ApiError> {
    let changed = db(state, move |store| {
        store.request_cancel(id).map_err(internal)
    })
    .await?;
    if changed {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError(StatusCode::CONFLICT, "Job is not cancelable"))
    }
}

async fn events(State(state): State<JobApi>) -> Result<impl IntoResponse, ApiError> {
    let permit = state
        .streams
        .clone()
        .try_acquire_owned()
        .map_err(|_| busy())?;
    // Short streams force periodic session revalidation on reconnect.
    // The permit is held for the lifetime of the stream, including disconnects.
    let stream =
        futures_util::stream::unfold((state, permit, 0_u8), |(state, permit, count)| async move {
            if count >= 15 {
                return None;
            }
            if count > 0 {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            let event = match snapshot(state.clone()).await {
                Ok(snapshot) => Event::default()
                    .event("snapshot")
                    .json_data(snapshot)
                    .unwrap_or_else(|_| {
                        Event::default()
                            .event("unavailable")
                            .data("Job state unavailable")
                    }),
                Err(_) => Event::default()
                    .event("unavailable")
                    .data("Job state unavailable"),
            };
            Some((Ok::<_, Infallible>(event), (state, permit, count + 1)))
        });
    Ok(Sse::new(stream))
}

pub fn routes(state: JobApi) -> Router {
    Router::new()
        .route("/jobs", get(list).post(enqueue))
        .route("/jobs/events", get(events))
        .route("/jobs/{id}/cancel", post(cancel))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, header},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn disabled_worker_rejects_submission_and_list_is_empty() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = crate::db::initialize(dir.path())?;
        let app = routes(JobApi::new(
            path,
            dir.path().to_path_buf(),
            WorkerStatus::new(false),
        ));
        let request = Request::builder()
            .method("POST")
            .uri("/jobs")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))?;
        let response = app.clone().oneshot(request).await?;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let response = app
            .oneshot(Request::builder().uri("/jobs").body(Body::empty())?)
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        Ok(())
    }
}
