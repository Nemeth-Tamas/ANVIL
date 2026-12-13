import { useEffect, useState } from "react";

type Job = {
  id: number;
  kind: string;
  state: string;
  progress: number;
  message: string;
  cancel_requested: boolean;
  created_at: number;
  started_at: number | null;
  finished_at: number | null;
};

type Snapshot = { worker: string; jobs: Job[] };

export function JobDashboard({ onExpired }: { onExpired: () => void }) {
  const [snapshot, setSnapshot] = useState<Snapshot>({ worker: "checking", jobs: [] });
  const [error, setError] = useState("");
  const [connected, setConnected] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let closed = false;
    const source = new EventSource("/api/jobs/events");
    async function refresh() {
      try {
        const response = await fetch("/api/jobs", { credentials: "same-origin" });
        if (closed) return;
        if (response.status === 401) {
          source.close();
          onExpired();
        } else if (response.ok) {
          const value = (await response.json()) as Snapshot;
          if (!closed) setSnapshot(value);
        }
      } catch {
        if (!closed) setConnected(false);
      }
    }
    source.addEventListener("snapshot", (event: MessageEvent<string>) => {
      if (closed) return;
      try {
        setSnapshot(JSON.parse(event.data) as Snapshot);
        setConnected(true);
      } catch {
        setConnected(false);
      }
    });
    source.addEventListener("unavailable", () => setConnected(false));
    source.onerror = () => {
      if (!closed) {
        setConnected(false);
        void refresh();
      }
    };
    void refresh();
    return () => {
      closed = true;
      source.close();
    };
  }, [onExpired]);

  async function mutate(path: string) {
    setBusy(true);
    setError("");
    try {
      const response = await fetch(path, {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/json" },
        body: "{}"
      });
      if (response.status === 401) {
        onExpired();
      } else if (!response.ok) {
        const body = await response.json().catch(() => null) as { error?: string } | null;
        setError(body?.error ?? "The operation could not be completed.");
      }
    } catch {
      setError("The ANVIL service could not be reached.");
    } finally {
      setBusy(false);
    }
  }

  const queued = snapshot.jobs.filter(job => job.state === "queued").length;
  const running = snapshot.jobs.filter(job => job.state === "running").length;
  const accepting = snapshot.worker === "ready" || snapshot.worker === "running";

  return (
    <section className="jobs-panel" aria-label="Shared job coordinator">
      <div className="jobs-heading">
        <div>
          <p className="eyebrow">M2 / SYNTHETIC WORKLOADS ONLY</p>
          <h2>Job coordinator</h2>
          <p className="muted">One execution lease. One isolated worker. No customer files.</p>
        </div>
        <button className="button job-submit" disabled={busy || !accepting || queued + running >= 20}
          onClick={() => void mutate("/api/jobs")}>Queue synthetic job <span aria-hidden="true">+</span></button>
      </div>
      <div className="job-metrics">
        <div><span>WORKER</span><strong>{snapshot.worker}</strong></div>
        <div><span>RUNNING</span><strong>{running} / 1</strong></div>
        <div><span>QUEUED</span><strong>{queued}</strong></div>
        <div><span>PROGRESS STREAM</span><strong>{connected ? "live" : "connecting"}</strong></div>
      </div>
      {error && <p className="error" role="alert">{error}</p>}
      {!accepting && <p className="muted">New work is disabled until isolation and capacity are available. Existing queued jobs are retained.</p>}
      <div className="job-list">
        {snapshot.jobs.length === 0 && <p className="muted">No jobs yet. Queue a synthetic workload to exercise the execution engine.</p>}
        {snapshot.jobs.map(job => (
          <article className="job-row" key={job.id}>
            <div className="job-name"><strong>#{job.id} · Synthetic</strong><small>{new Date(job.created_at * 1000).toLocaleString()}</small></div>
            <div className="job-progress"><progress value={job.progress} max={100} aria-label={`Job ${job.id} progress`} /><span>{job.progress}% · {job.message}</span></div>
            <span className={`job-state state-${job.state}`}>{job.cancel_requested && job.state === "running" ? "canceling" : job.state}</span>
            {(job.state === "queued" || job.state === "running") && <button className="button button-quiet" disabled={busy || job.cancel_requested} onClick={() => void mutate(`/api/jobs/${job.id}/cancel`)}>Cancel</button>}
          </article>
        ))}
      </div>
      <p className="fine-print">Synthetic limit: 256 MiB worker RAM, 64 MiB private workspace, 45-second runtime; latest 200 completed jobs retained.</p>
    </section>
  );
}
