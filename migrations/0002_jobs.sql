CREATE TABLE jobs (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind = 'synthetic'),
    state TEXT NOT NULL DEFAULT 'queued'
        CHECK (state IN ('queued', 'running', 'succeeded', 'failed', 'canceled', 'interrupted')),
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    started_at INTEGER,
    finished_at INTEGER,
    lease_token TEXT,
    cancel_requested INTEGER NOT NULL DEFAULT 0 CHECK (cancel_requested IN (0, 1)),
    CHECK ((state = 'running') = (lease_token IS NOT NULL)),
    CHECK ((state IN ('queued', 'running')) = (finished_at IS NULL)),
    CHECK (state != 'queued' OR (started_at IS NULL AND cancel_requested = 0)),
    CHECK (state != 'running' OR started_at IS NOT NULL)
) STRICT;

CREATE UNIQUE INDEX jobs_single_running ON jobs (state) WHERE state = 'running';
CREATE INDEX jobs_queue_order ON jobs (id) WHERE state = 'queued';
