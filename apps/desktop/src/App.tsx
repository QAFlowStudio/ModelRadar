import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";

type AppInfo = {
  name: string;
  version: string;
  platform: string;
};

type RuntimeState = "checking" | "connected" | "preview";

export default function App() {
  const { t, i18n } = useTranslation();
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [runtimeState, setRuntimeState] = useState<RuntimeState>("checking");
  const language = i18n.resolvedLanguage?.startsWith("zh") ? "zh-CN" : "en";

  useEffect(() => {
    invoke<AppInfo>("get_app_info")
      .then((info) => {
        setAppInfo(info);
        setRuntimeState("connected");
      })
      .catch(() => setRuntimeState("preview"));
  }, []);

  useEffect(() => {
    document.documentElement.lang = language;
    document.title = t("app.title");
  }, [language, t]);

  const toggleLanguage = () => {
    void i18n.changeLanguage(language === "zh-CN" ? "en" : "zh-CN");
  };

  return (
    <main className="app-shell">
      <header className="topbar">
        <a className="brand" href="#" aria-label={t("app.home")}>
          <span className="brand-mark">M</span>
          <span>ModelRadar</span>
        </a>
        <div className="topbar-actions">
          <span className="version-tag">{t("app.version")}</span>
          <button
            className="language-toggle"
            type="button"
            onClick={toggleLanguage}
            aria-label={t("language.switchLabel")}
            title={t("language.switchLabel")}
          >
            {language === "zh-CN" ? "EN" : "中文"}
          </button>
        </div>
      </header>

      <section className="hero">
        <div className="eyebrow"><span className="pulse" /> {t("hero.eyebrow")}</div>
        <h1>{t("hero.titleLine1")}<br /><span>{t("hero.titleLine2")}</span></h1>
        <p className="hero-copy">{t("hero.description")}</p>
        <div className="runtime-status" role="status">
          <span className={appInfo ? "status-dot online" : "status-dot"} />
          <span>{t(`runtime.${runtimeState}`)}</span>
          {appInfo && <span className="runtime-version">{appInfo.version} · {appInfo.platform}</span>}
        </div>
      </section>

      <section className="cards" aria-label={t("features.ariaLabel")}>
        <article className="feature-card">
          <span className="card-index">01</span>
          <h2>{t("features.discover.title")}</h2>
          <p>{t("features.discover.description")}</p>
          <span className="card-state">{t("features.status")}</span>
        </article>
        <article className="feature-card">
          <span className="card-index">02</span>
          <h2>{t("features.verify.title")}</h2>
          <p>{t("features.verify.description")}</p>
          <span className="card-state">{t("features.status")}</span>
        </article>
        <article className="feature-card">
          <span className="card-index">03</span>
          <h2>{t("features.switch.title")}</h2>
          <p>{t("features.switch.description")}</p>
          <span className="card-state">{t("features.status")}</span>
        </article>
      </section>

      <footer className="footer">
        <span>{t("footer.tagline")}</span>
        <span>{t("footer.status")}</span>
      </footer>
    </main>
  );
}
