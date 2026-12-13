import { useCallback, useEffect, useState } from "react";
import { JobDashboard } from "./JobDashboard";
import type { FormEvent } from "react";
import { createRoot } from "react-dom/client";
import "./style.css";

type SessionInfo = {
  authenticated: boolean;
  application: string;
  version: string;
};

function App() {
  const [authenticated, setAuthenticated] = useState(false);
  const [checking, setChecking] = useState(true);
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [version, setVersion] = useState("");
  const expireSession = useCallback(() => setAuthenticated(false), []);

  async function refreshSession() {
    try {
      const response = await fetch("/api/session", { credentials: "same-origin" });
      if (response.ok) {
        const session = (await response.json()) as SessionInfo;
        setAuthenticated(session.authenticated);
        setVersion(session.version);
      } else {
        setAuthenticated(false);
      }
    } catch {
      setError("The ANVIL service could not be reached.");
    } finally {
      setChecking(false);
    }
  }

  useEffect(() => {
    void refreshSession();
  }, []);

  async function handleLogin(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError("");

    try {
      const response = await fetch("/api/login", {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ password })
      });

      if (response.status === 204) {
        setPassword("");
        await refreshSession();
      } else if (response.status === 429) {
        setError("Too many attempts. Wait a minute and try again.");
      } else {
        setError("Authentication failed. Check the password and try again.");
      }
    } catch {
      setError("The ANVIL service could not be reached.");
    }
  }

  async function handleLogout() {
    await fetch("/api/logout", { method: "POST", credentials: "same-origin" });
    setAuthenticated(false);
    setPassword("");
    setError("");
  }

  return (
    <main className="page">
      <header className="topbar">
        <div className="brand"><span className="brand-mark">A</span> ANVIL</div>
        <span className="topbar-label">CELLNET / SERVICE ENGINEERING</span>
      </header>

      <section className="hero">
        <p className="eyebrow">INTERNAL ENGINEERING APPLIANCE</p>
        <h1>Tools that put<br /><span>things back together.</span></h1>
        <p className="intro">
          A single workspace for file diagnostics, recovery and deployment engineering.
        </p>
      </section>

      <section className="panel" aria-live="polite">
        {checking ? (
          <p className="muted">Checking service session…</p>
        ) : authenticated ? (
          <div className="authenticated">
            <div className="status-line"><span className="status-dot" /> AUTHENTICATED</div>
            <h2>Engineering console online.</h2>
            <p className="muted">The shared job coordinator is available for synthetic workloads. Rescue and Forge are not enabled yet.</p>
            <div className="panel-footer">
              <span className="version">ANVIL {version}</span>
              <button className="button button-quiet" onClick={() => void handleLogout()}>Sign out</button>
            </div>
          </div>
        ) : (
          <form onSubmit={(event) => void handleLogin(event)} className="login-form">
            <div className="status-line"><span className="status-dot status-dot-muted" /> OPERATOR ACCESS</div>
            <h2>Welcome back.</h2>
            <label htmlFor="password">Password</label>
            <input
              id="password"
              type="password"
              autoComplete="current-password"
              value={password}
              onChange={(event) => setPassword(event.target.value)}
              required
              maxLength={1024}
            />
            {error && <p className="error" role="alert">{error}</p>}
            <button className="button" type="submit" disabled={!password}>Unlock ANVIL <span aria-hidden="true">→</span></button>
            <p className="fine-print">Access is restricted to the configured operator credential.</p>
          </form>
        )}
      </section>

      {authenticated && <JobDashboard onExpired={expireSession} />}

      <footer className="footer">
        <span>RESCUE <i>·</i> FORGE <i>·</i> ONE WORKSPACE</span>
        <span>PRIVATE SERVICE / NOT PUBLICLY EXPOSED</span>
      </footer>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<App />);
