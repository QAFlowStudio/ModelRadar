import { describe, expect, it } from "vitest";
import {
  emptyQuery,
  filterCatalogItems,
  formatTimestamp,
  isConfirmedFreeApi,
  isFreeApiCategory,
  isStaleEvidence,
  needsEvidenceWarning,
  statusTone,
} from "./catalog-utils";
import type { CatalogListItem } from "./types";

const items: CatalogListItem[] = [
  {
    model_id: "gpt-4o-mini",
    model_name: "GPT-4o Mini",
    provider_id: "openai",
    provider_name: "OpenAI",
    access_option_id: "openai-api",
    access_type: "api",
    free_type: "free_limited",
    verification_status: "verified",
    service_status: "available",
    regions: ["US"],
    capabilities: ["chat", "tool_calling"],
    last_verified_at: "2026-12-01T00:00:00Z",
  },
  {
    model_id: "web-model",
    model_name: "Web Model",
    provider_id: "web-provider",
    provider_name: "Web Provider",
    access_option_id: "web-only",
    access_type: "web",
    free_type: "free_web_only",
    verification_status: "unverified",
    service_status: "not_checked",
    regions: [],
    capabilities: ["chat"],
    last_verified_at: null,
  },
  {
    model_id: "trial-model",
    model_name: "Trial Model",
    provider_id: "trial-provider",
    provider_name: "Trial Provider",
    access_option_id: "trial-api",
    access_type: "api",
    free_type: "trial",
    verification_status: "disputed",
    service_status: "unknown",
    regions: ["EU"],
    capabilities: ["chat", "code"],
    last_verified_at: "2026-01-01T00:00:00Z",
  },
];

describe("free category semantics", () => {
  it("only free_tier and free_limited are free API categories", () => {
    expect(isFreeApiCategory("free_tier")).toBe(true);
    expect(isFreeApiCategory("free_limited")).toBe(true);
    for (const type of ["trial", "local_open_model", "free_web_only", "unknown"] as const) {
      expect(isFreeApiCategory(type)).toBe(false);
    }
  });

  it("never presents free_web_only, trial or local_open_model as a confirmed free API", () => {
    for (const freeType of ["trial", "local_open_model", "free_web_only", "unknown"] as const) {
      expect(
        isConfirmedFreeApi({
          access_type: "api",
          free_type: freeType,
          verification_status: "verified",
        }),
      ).toBe(false);
    }
    expect(
      isConfirmedFreeApi({
        access_type: "api",
        free_type: "free_limited",
        verification_status: "verified",
      }),
    ).toBe(true);
  });
});

describe("evidence freshness and status warnings", () => {
  it("warns for unverified, stale, disputed or missing verification timestamps", () => {
    expect(needsEvidenceWarning("verified", "2026-12-01T00:00:00Z")).toBe(false);
    expect(needsEvidenceWarning("unverified", "2026-12-01T00:00:00Z")).toBe(true);
    expect(needsEvidenceWarning("verified", null)).toBe(true);
    expect(needsEvidenceWarning("disputed", "2026-12-01T00:00:00Z")).toBe(true);
  });

  it("treats missing or old checks as stale", () => {
    const now = new Date("2026-12-27T00:00:00Z");
    expect(isStaleEvidence(null, now)).toBe(true);
    expect(isStaleEvidence("2026-12-01T00:00:00Z", now)).toBe(false);
    expect(isStaleEvidence("2026-01-01T00:00:00Z", now)).toBe(true);
  });

  it("maps verification states to tones", () => {
    expect(statusTone("verified")).toBe("ok");
    expect(statusTone("stale")).toBe("warning");
    expect(statusTone("disputed")).toBe("danger");
  });
});

describe("catalog filtering", () => {
  it("returns all items for an empty query", () => {
    expect(filterCatalogItems(items, emptyQuery())).toHaveLength(3);
  });

  it("supports combined text, provider, free type, region, capability and status filters", () => {
    expect(filterCatalogItems(items, { ...emptyQuery(), text: "mini" })).toHaveLength(1);
    expect(
      filterCatalogItems(items, { ...emptyQuery(), provider_id: "trial-provider" })[0].model_id,
    ).toBe("trial-model");
    expect(
      filterCatalogItems(items, { ...emptyQuery(), free_type: "free_web_only" })[0].model_id,
    ).toBe("web-model");
    expect(filterCatalogItems(items, { ...emptyQuery(), region: "EU" })).toHaveLength(1);
    expect(filterCatalogItems(items, { ...emptyQuery(), capability: "code" })).toHaveLength(1);
    expect(
      filterCatalogItems(items, { ...emptyQuery(), verification_status: "disputed" })[0].model_id,
    ).toBe("trial-model");
    expect(
      filterCatalogItems(items, {
        ...emptyQuery(),
        provider_id: "openai",
        capability: "tool_calling",
        verification_status: "verified",
      }),
    ).toHaveLength(1);
  });

  it("respects limit and offset", () => {
    expect(filterCatalogItems(items, { ...emptyQuery(), limit: 1, offset: 1 })).toHaveLength(1);
  });
});

describe("locale-aware formatting", () => {
  it("formats ISO timestamps for zh-CN and en-US", () => {
    const value = "2026-12-27T10:30:00Z";
    expect(formatTimestamp(value, "zh-CN")).toContain("2026");
    expect(formatTimestamp(value, "en-US")).toContain("2026");
    expect(formatTimestamp(null, "en-US")).toBe("");
  });
});
