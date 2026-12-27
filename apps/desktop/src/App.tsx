import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import * as api from "./api";
import {
  CAPABILITIES,
  FREE_TYPES,
  VERIFICATION_STATUSES,
  emptyQuery,
  formatTimestamp,
  isConfirmedFreeApi,
  needsEvidenceWarning,
  statusTone,
} from "./catalog-utils";
import type {
  AppInfo,
  Capability,
  CatalogDetail,
  CatalogListItem,
  CatalogQuery,
  CatalogSyncStatus,
  FreeType,
  LibraryItem,
  VerificationStatus,
} from "./types";

type RuntimeState = "checking" | "connected" | "preview";
type Tab = "catalog" | "favorites" | "sync";

export default function App() {
  const { t, i18n } = useTranslation();
  const language = i18n.resolvedLanguage?.startsWith("zh") ? "zh-CN" : "en";
  const locale = language === "zh-CN" ? "zh-CN" : "en-US";

  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [runtimeState, setRuntimeState] = useState<RuntimeState>("checking");
  const [tab, setTab] = useState<Tab>("catalog");
  const [query, setQuery] = useState<CatalogQuery>(emptyQuery());
  const [items, setItems] = useState<CatalogListItem[]>([]);
  const [catalogLoading, setCatalogLoading] = useState(false);
  const [catalogError, setCatalogError] = useState<string | null>(null);
  const [selectedModelId, setSelectedModelId] = useState<string | null>(null);
  const [detail, setDetail] = useState<CatalogDetail | null>(null);
  const [detailError, setDetailError] = useState<string | null>(null);
  const [libraryItem, setLibraryItem] = useState<LibraryItem | null>(null);
  const [noteDraft, setNoteDraft] = useState("");
  const [tagsDraft, setTagsDraft] = useState("");
  const [favorites, setFavorites] = useState<LibraryItem[]>([]);
  const [syncStatus, setSyncStatus] = useState<CatalogSyncStatus | null>(null);
  const [syncing, setSyncing] = useState(false);
  const [syncMessage, setSyncMessage] = useState<string | null>(null);
  const [libraryMessage, setLibraryMessage] = useState<string | null>(null);

  const providerOptions = useMemo(() => {
    const map = new Map<string, string>();
    for (const item of items) map.set(item.provider_id, item.provider_name);
    return [...map.entries()].sort((a, b) => a[1].localeCompare(b[1]));
  }, [items]);

  const refreshCatalog = useCallback(async (currentQuery: CatalogQuery) => {
    setCatalogLoading(true);
    setCatalogError(null);
    try {
      setItems(await api.catalogList(currentQuery));
    } catch (error) {
      setItems([]);
      setCatalogError(error instanceof Error ? error.message : String(error));
    } finally {
      setCatalogLoading(false);
    }
  }, []);

  const refreshSyncStatus = useCallback(async () => {
    try {
      setSyncStatus(await api.catalogSyncStatus());
    } catch (error) {
      setSyncMessage(error instanceof Error ? error.message : String(error));
    }
  }, []);

  const refreshFavorites = useCallback(async () => {
    try {
      setFavorites(await api.libraryListFavorites());
    } catch (error) {
      setLibraryMessage(error instanceof Error ? error.message : String(error));
    }
  }, []);

  const loadSelection = useCallback(async (modelId: string) => {
    setDetailError(null);
    try {
      const [loadedDetail, loadedLibrary] = await Promise.all([
        api.catalogGetDetail(modelId),
        api.libraryGet("model", modelId),
      ]);
      setDetail(loadedDetail);
      setLibraryItem(loadedLibrary);
      setNoteDraft(loadedLibrary?.note ?? "");
      setTagsDraft((loadedLibrary?.tags ?? []).join(", "));
    } catch (error) {
      setDetail(null);
      setDetailError(error instanceof Error ? error.message : String(error));
    }
  }, []);

  useEffect(() => {
    let active = true;
    api
      .getAppInfo()
      .then((info) => {
        if (!active) return;
        setAppInfo(info);
        setRuntimeState("connected");
      })
      .catch(() => {
        if (active) setRuntimeState("preview");
      });
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    if (runtimeState !== "connected") return;
    void refreshCatalog(query);
  }, [runtimeState, query, refreshCatalog]);

  useEffect(() => {
    if (runtimeState !== "connected") return;
    void refreshSyncStatus();
    void refreshFavorites();
  }, [runtimeState, refreshSyncStatus, refreshFavorites]);

  useEffect(() => {
    document.documentElement.lang = language;
    document.title = t("app.title");
  }, [language, t]);

  const updateQuery = (patch: Partial<CatalogQuery>) => {
    setQuery((previous) => ({ ...previous, ...patch, offset: 0 }));
  };

  const handleSelect = (modelId: string) => {
    setSelectedModelId(modelId);
    setTab("catalog");
    void loadSelection(modelId);
  };

  const saveLibrary = async (changes: {
    is_favorite?: boolean;
    note?: string | null;
    tags?: string[];
  }) => {
    if (!selectedModelId) return;
    const base: LibraryItem = libraryItem ?? {
      target_type: "model",
      target_id: selectedModelId,
      is_favorite: false,
      note: null,
      tags: [],
      updated_at: new Date().toISOString(),
    };
    const next: LibraryItem = {
      ...base,
      ...changes,
      updated_at: new Date().toISOString(),
    };
    try {
      await api.libraryUpsert(next);
      setLibraryItem(next);
      setLibraryMessage(null);
      await refreshFavorites();
    } catch (error) {
      setLibraryMessage(
        t("catalog.detail.libraryError", {
          message: error instanceof Error ? error.message : String(error),
        }),
      );
    }
  };

  const handleSync = async () => {
    setSyncing(true);
    setSyncMessage(null);
    try {
      const report = await api.catalogSyncNow();
      setSyncMessage(t("sync.success", { version: report.catalog_version }));
      await Promise.all([refreshSyncStatus(), refreshCatalog(query)]);
      if (selectedModelId) await loadSelection(selectedModelId);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      setSyncMessage(t("sync.failed", { message }));
      await refreshSyncStatus();
    } finally {
      setSyncing(false);
    }
  };

  const toggleLanguage = () => {
    void i18n.changeLanguage(language === "zh-CN" ? "en" : "zh-CN");
  };

  const renderBadges = (item: CatalogListItem) => {
    const warning = needsEvidenceWarning(item.verification_status, item.last_verified_at);
    const freeApi = isConfirmedFreeApi(item);
    return (
      <div className="badge-row">
        <span className={`badge tone-${statusTone(item.verification_status)}`}>
          {t(`catalog.verificationStatus.${item.verification_status}`)}
        </span>
        <span className={`badge ${freeApi ? "tone-ok" : "tone-neutral"}`}>
          {t(`catalog.freeType.${item.free_type}`)}
        </span>
        {warning && <span className="badge tone-warning">{t("catalog.warnings.noEvidence")}</span>}
        {!freeApi && item.access_type === "api" && (
          <span className="badge tone-warning">{t("catalog.warnings.notFreeApi")}</span>
        )}
      </div>
    );
  };

  const renderCatalog = () => (
    <section className="panel-grid">
      <div className="catalog-column">
        <div className="panel-heading">
          <div>
            <h2>{t("catalog.title")}</h2>
            <p className="muted">{t("catalog.subtitle")}</p>
          </div>
          <span className="count-pill">{t("catalog.resultsCount", { count: items.length })}</span>
        </div>

        <div className="filters">
          <input
            type="search"
            value={query.text ?? ""}
            placeholder={t("catalog.searchPlaceholder")}
            aria-label={t("catalog.searchPlaceholder")}
            onChange={(event) => updateQuery({ text: event.target.value })}
          />
          <select
            aria-label={t("catalog.filters.provider")}
            value={query.provider_id ?? ""}
            onChange={(event) => updateQuery({ provider_id: event.target.value || null })}
          >
            <option value="">{t("catalog.filters.provider")}: {t("catalog.filters.all")}</option>
            {providerOptions.map(([id, name]) => (
              <option key={id} value={id}>{name}</option>
            ))}
          </select>
          <select
            aria-label={t("catalog.filters.freeType")}
            value={query.free_type ?? ""}
            onChange={(event) =>
              updateQuery({ free_type: (event.target.value || null) as FreeType | null })
            }
          >
            <option value="">{t("catalog.filters.freeType")}: {t("catalog.filters.all")}</option>
            {FREE_TYPES.map((type) => (
              <option key={type} value={type}>{t(`catalog.freeType.${type}`)}</option>
            ))}
          </select>
          <select
            aria-label={t("catalog.filters.verificationStatus")}
            value={query.verification_status ?? ""}
            onChange={(event) =>
              updateQuery({
                verification_status: (event.target.value || null) as VerificationStatus | null,
              })
            }
          >
            <option value="">{t("catalog.filters.verificationStatus")}: {t("catalog.filters.all")}</option>
            {VERIFICATION_STATUSES.map((status) => (
              <option key={status} value={status}>{t(`catalog.verificationStatus.${status}`)}</option>
            ))}
          </select>
          <select
            aria-label={t("catalog.filters.capability")}
            value={query.capability ?? ""}
            onChange={(event) =>
              updateQuery({ capability: (event.target.value || null) as Capability | null })
            }
          >
            <option value="">{t("catalog.filters.capability")}: {t("catalog.filters.all")}</option>
            {CAPABILITIES.map((capability) => (
              <option key={capability} value={capability}>
                {t(`catalog.capability.${capability}`)}
              </option>
            ))}
          </select>
          <button type="button" className="ghost" onClick={() => setQuery(emptyQuery())}>
            {t("catalog.filters.reset")}
          </button>
        </div>

        {runtimeState === "preview" && (
          <div className="notice" role="status">{t("runtime.preview")}</div>
        )}
        {catalogError && <div className="notice error" role="alert">{t("catalog.error", { message: catalogError })}</div>}
        {catalogLoading && <div className="notice" role="status">{t("catalog.loading")}</div>}
        {!catalogLoading && !catalogError && items.length === 0 && (
          <div className="notice empty" role="status">{t("catalog.empty")}</div>
        )}

        <ul className="item-list">
          {items.map((item) => (
            <li key={item.access_option_id}>
              <button
                type="button"
                className={`item-card ${selectedModelId === item.model_id ? "selected" : ""}`}
                onClick={() => handleSelect(item.model_id)}
              >
                <div className="item-main">
                  <strong>{item.model_name}</strong>
                  <span className="muted">{item.provider_name}</span>
                  <span className="mono">{item.access_type}</span>
                </div>
                {renderBadges(item)}
              </button>
            </li>
          ))}
        </ul>
      </div>

      <aside className="detail-column">
        <h2>{t("catalog.detail.title")}</h2>
        {!selectedModelId && <p className="muted">{t("catalog.detail.selectPrompt")}</p>}
        {detailError && <div className="notice error" role="alert">{detailError}</div>}
        {detail && (
          <div className="detail-body">
            <div className="detail-header">
              <div>
                <h3>{detail.model.name}</h3>
                <span className="mono">{detail.model.model_id}</span>
              </div>
              <button
                type="button"
                className={libraryItem?.is_favorite ? "primary" : "ghost"}
                onClick={() => void saveLibrary({ is_favorite: !libraryItem?.is_favorite })}
              >
                {t(
                  libraryItem?.is_favorite
                    ? "catalog.detail.favoriteRemove"
                    : "catalog.detail.favoriteAdd",
                )}
              </button>
            </div>

            <div className="detail-section">
              <h4>{t("catalog.detail.providers")}</h4>
              <ul className="plain-list">
                {detail.providers.map((provider) => (
                  <li key={provider.provider_id}>
                    <a href={provider.official_url} target="_blank" rel="noreferrer">
                      {provider.name}
                    </a>
                    <span className="mono">{provider.status}</span>
                  </li>
                ))}
              </ul>
            </div>

            <div className="detail-section">
              <h4>{t("catalog.detail.accessOptions")}</h4>
              {detail.access_options.map((option) => (
                <div key={option.access_option_id} className="option-card">
                  <div className="option-title">
                    <strong>{t(`catalog.accessType.${option.access_type}`)}</strong>
                    <span className={`badge tone-${statusTone(option.verification_status)}`}>
                      {t(`catalog.verificationStatus.${option.verification_status}`)}
                    </span>
                    <span className="badge tone-neutral">
                      {t(`catalog.freeType.${option.free_type}`)}
                    </span>
                  </div>
                  <dl className="kv">
                    <dt>{t("catalog.detail.regions")}</dt>
                    <dd>
                      {option.regions.length
                        ? option.regions.join(", ")
                        : t("catalog.detail.unknownRegions")}
                    </dd>
                    <dt>{t("catalog.detail.accountRequirement")}</dt>
                    <dd>{option.account_requirement ?? t("catalog.detail.none")}</dd>
                    <dt>{t("catalog.detail.quota")}</dt>
                    <dd>
                      {option.quota
                        ? `${option.quota.period}: ${option.quota.requests ?? "?"} req, ${option.quota.tokens ?? "?"} tokens, ${option.quota.rpm ?? "?"} rpm, ${option.quota.tpm ?? "?"} tpm`
                        : t("catalog.detail.none")}
                    </dd>
                    <dt>{t("catalog.detail.apiProtocol")}</dt>
                    <dd>{option.api_protocol ?? t("catalog.detail.none")}</dd>
                    <dt>{t("catalog.detail.baseUrl")}</dt>
                    <dd className="mono">{option.base_url ?? t("catalog.detail.none")}</dd>
                    <dt>{t("catalog.detail.lastVerified")}</dt>
                    <dd>{formatTimestamp(option.last_verified_at, locale) || t("catalog.detail.unknown")}</dd>
                    <dt>{t("catalog.detail.source")}</dt>
                    <dd>
                      <a href={option.official_url} target="_blank" rel="noreferrer">
                        {t("catalog.detail.officialLink")}
                      </a>
                    </dd>
                  </dl>
                </div>
              ))}
            </div>

            <div className="detail-section">
              <h4>{t("catalog.detail.evidence")}</h4>
              {detail.evidence.length === 0 && <p className="muted">{t("catalog.detail.none")}</p>}
              <ul className="plain-list">
                {detail.evidence.map((record) => (
                  <li key={record.evidence_id}>
                    <div className="evidence-head">
                      <span className={`badge tone-${statusTone(record.evidence_status)}`}>
                        {t(`catalog.verificationStatus.${record.evidence_status}`)}
                      </span>
                      <span className="mono">{record.source_type}</span>
                      <span>{formatTimestamp(record.checked_at, locale) || t("catalog.detail.unknown")}</span>
                    </div>
                    <p>{record.claim}</p>
                    <a href={record.source_url} target="_blank" rel="noreferrer">
                      {t("catalog.detail.source")}
                    </a>
                  </li>
                ))}
              </ul>
            </div>

            <div className="detail-section">
              <label className="field-label" htmlFor="personal-note">
                {t("catalog.detail.noteLabel")}
              </label>
              <textarea
                id="personal-note"
                rows={2}
                value={noteDraft}
                onChange={(event) => setNoteDraft(event.target.value)}
              />
              <button type="button" className="ghost" onClick={() => void saveLibrary({ note: noteDraft || null })}>
                {t("catalog.detail.noteSave")}
              </button>

              <label className="field-label" htmlFor="personal-tags">
                {t("catalog.detail.tagsLabel")}
              </label>
              <input
                id="personal-tags"
                value={tagsDraft}
                onChange={(event) => setTagsDraft(event.target.value)}
              />
              <button
                type="button"
                className="ghost"
                onClick={() =>
                  void saveLibrary({
                    tags: tagsDraft
                      .split(",")
                      .map((tag) => tag.trim())
                      .filter(Boolean),
                  })
                }
              >
                {t("catalog.detail.tagsSave")}
              </button>
              {libraryMessage && <p className="muted">{libraryMessage}</p>}
            </div>
          </div>
        )}
      </aside>
    </section>
  );

  const renderFavorites = () => (
    <section className="single-panel">
      <h2>{t("favorites.title")}</h2>
      {favorites.length === 0 && <p className="muted">{t("favorites.empty")}</p>}
      <ul className="item-list">
        {favorites.map((item) => (
          <li key={`${item.target_type}:${item.target_id}`} className="favorite-row">
            <div>
              <strong className="mono">{item.target_id}</strong>
              {item.note && <p className="muted">{t("favorites.note")}: {item.note}</p>}
              {item.tags.length > 0 && (
                <p className="muted">{t("favorites.tags")}: {item.tags.join(", ")}</p>
              )}
            </div>
            <div className="row-actions">
              {item.target_type === "model" && (
                <button type="button" className="ghost" onClick={() => handleSelect(item.target_id)}>
                  {t("favorites.viewDetail")}
                </button>
              )}
              <button
                type="button"
                className="ghost"
                onClick={() =>
                  void api
                    .libraryUpsert({ ...item, is_favorite: false, updated_at: new Date().toISOString() })
                    .then(refreshFavorites)
                }
              >
                {t("catalog.detail.favoriteRemove")}
              </button>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );

  const renderSync = () => (
    <section className="single-panel">
      <h2>{t("sync.title")}</h2>
      <dl className="kv wide">
        <dt>{t("sync.version")}</dt>
        <dd>{syncStatus?.catalog_version ?? t("catalog.detail.unknown")}</dd>
        <dt>{t("sync.lastSuccess")}</dt>
        <dd>
          {syncStatus?.state.last_successful_sync
            ? formatTimestamp(syncStatus.state.last_successful_sync, locale)
            : t("sync.never")}
        </dd>
        <dt>{t("sync.source")}</dt>
        <dd className="mono">{syncStatus?.source_url ?? t("catalog.detail.unknown")}</dd>
      </dl>
      <button type="button" className="primary" disabled={syncing} onClick={() => void handleSync()}>
        {syncing ? t("sync.syncing") : t("sync.now")}
      </button>
      {syncMessage && <p className="notice" role="status">{syncMessage}</p>}
      <p className="muted">{t("sync.offlineHint")}</p>
    </section>
  );

  return (
    <main className="app-shell">
      <header className="topbar">
        <a className="brand" href="#" aria-label={t("app.home")}>
          <span className="brand-mark">M</span>
          <span>ModelRadar</span>
        </a>
        <nav className="nav-tabs" aria-label={t("app.title")}>
          {(["catalog", "favorites", "sync"] as Tab[]).map((name) => (
            <button
              key={name}
              type="button"
              className={tab === name ? "nav-tab active" : "nav-tab"}
              onClick={() => setTab(name)}
            >
              {t(`app.nav.${name}`)}
            </button>
          ))}
        </nav>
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

      <section className="hero compact">
        <div className="eyebrow"><span className="pulse" /> {t("hero.eyebrow")}</div>
        <h1>{t("hero.titleLine1")} <span>{t("hero.titleLine2")}</span></h1>
        <p className="hero-copy">{t("hero.description")}</p>
        <div className="runtime-status" role="status">
          <span className={appInfo ? "status-dot online" : "status-dot"} />
          <span>{t(`runtime.${runtimeState}`)}</span>
          {appInfo && <span className="runtime-version">{appInfo.version} · {appInfo.platform}</span>}
        </div>
      </section>

      {tab === "catalog" && renderCatalog()}
      {tab === "favorites" && renderFavorites()}
      {tab === "sync" && renderSync()}

      <footer className="footer">
        <span>{t("footer.tagline")}</span>
        <span>{t("footer.status")}</span>
      </footer>
    </main>
  );
}
