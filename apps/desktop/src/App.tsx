import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type AppInfo = {
  name: string;
  version: string;
  platform: string;
};

export default function App() {
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [runtimeMessage, setRuntimeMessage] = useState("Checking desktop runtime…");

  useEffect(() => {
    invoke<AppInfo>("get_app_info")
      .then((info) => {
        setAppInfo(info);
        setRuntimeMessage("Desktop runtime connected");
      })
      .catch(() => {
        setRuntimeMessage("Preview mode — launch through the Tauri desktop shell for native IPC");
      });
  }, []);

  return (
    <main className="app-shell">
      <header className="topbar">
        <a className="brand" href="#" aria-label="ModelRadar home">
          <span className="brand-mark">M</span>
          <span>ModelRadar</span>
        </a>
        <span className="version-tag">DESKTOP · V0.1 FOUNDATION</span>
      </header>

      <section className="hero">
        <div className="eyebrow"><span className="pulse" /> MODEL ACCESS, MADE CLEAR</div>
        <h1>Find the right model.<br /><span>Know what’s really free.</span></h1>
        <p className="hero-copy">
          Discover AI model access options, understand their limits, and manage your
          own provider connections from one Windows desktop app.
        </p>
        <div className="runtime-status" role="status">
          <span className={appInfo ? "status-dot online" : "status-dot"} />
          <span>{runtimeMessage}</span>
          {appInfo && <span className="runtime-version">{appInfo.version} · {appInfo.platform}</span>}
        </div>
      </section>

      <section className="cards" aria-label="Product foundations">
        <article className="feature-card">
          <span className="card-index">01</span>
          <h2>Discover</h2>
          <p>Browse API, web, trial, and local model access options in one catalog.</p>
          <span className="card-state">FOUNDATION IN PROGRESS</span>
        </article>
        <article className="feature-card">
          <span className="card-index">02</span>
          <h2>Verify</h2>
          <p>See source evidence, eligibility notes, limits, and last-checked dates.</p>
          <span className="card-state">FOUNDATION IN PROGRESS</span>
        </article>
        <article className="feature-card">
          <span className="card-index">03</span>
          <h2>Switch</h2>
          <p>Configure your own provider and choose a model when you need it.</p>
          <span className="card-state">FOUNDATION IN PROGRESS</span>
        </article>
      </section>

      <footer className="footer">
        <span>ModelRadar · Personal-first model access manager</span>
        <span>V0.1 is the desktop foundation. Catalog and provider features are not implemented yet.</span>
      </footer>
    </main>
  );
}
