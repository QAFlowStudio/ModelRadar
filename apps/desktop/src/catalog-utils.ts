import type {
  AccessOption,
  CatalogListItem,
  CatalogQuery,
  EvidenceStatus,
  FreeType,
  VerificationStatus,
} from "./types";

export const FREE_TYPES: FreeType[] = [
  "free_tier",
  "free_limited",
  "trial",
  "local_open_model",
  "free_web_only",
  "unknown",
];

export const VERIFICATION_STATUSES: VerificationStatus[] = [
  "verified",
  "provider_stated",
  "unverified",
  "stale",
  "disputed",
];

export const CAPABILITIES = [
  "chat",
  "tool_calling",
  "json_mode",
  "image_input",
  "audio_input",
  "audio_output",
  "embeddings",
  "code",
  "reasoning",
] as const;

export const STALE_AFTER_DAYS = 90;

/** Only ongoing documented free API categories may be presented as free API. */
export function isFreeApiCategory(freeType: FreeType): boolean {
  return freeType === "free_tier" || freeType === "free_limited";
}

export function isConfirmedFreeApi(option: Pick<AccessOption, "access_type" | "free_type" | "verification_status">): boolean {
  return (
    (option.access_type === "api" || option.access_type === "third_party_hosted_api") &&
    isFreeApiCategory(option.free_type) &&
    (option.verification_status === "verified" ||
      option.verification_status === "provider_stated")
  );
}

export function needsEvidenceWarning(status: VerificationStatus, lastVerifiedAt: string | null): boolean {
  return status === "unverified" || status === "stale" || status === "disputed" || lastVerifiedAt === null;
}

export function isStaleEvidence(checkedAt: string | null, now: Date = new Date()): boolean {
  if (!checkedAt) return true;
  const parsed = Date.parse(checkedAt);
  if (Number.isNaN(parsed)) return true;
  const ageDays = (now.getTime() - parsed) / (24 * 60 * 60 * 1000);
  return ageDays > STALE_AFTER_DAYS;
}

export function statusTone(status: VerificationStatus | EvidenceStatus): "ok" | "warning" | "danger" {
  switch (status) {
    case "verified":
      return "ok";
    case "disputed":
      return "danger";
    default:
      return "warning";
  }
}

export function emptyQuery(): CatalogQuery {
  return {
    text: null,
    provider_id: null,
    free_type: null,
    region: null,
    capability: null,
    verification_status: null,
    limit: 100,
    offset: 0,
  };
}

function normalizeText(value: string): string {
  return value.trim().toLowerCase();
}

/** Client-side mirror of the Rust query semantics, used to keep UI filters consistent with IPC results. */
export function filterCatalogItems(items: CatalogListItem[], query: CatalogQuery): CatalogListItem[] {
  const text = query.text ? normalizeText(query.text) : "";
  return items
    .filter((item) => {
      if (text) {
        const haystack = normalizeText(
          `${item.model_name} ${item.model_id} ${item.provider_name} ${item.provider_id}`,
        );
        if (!haystack.includes(text)) return false;
      }
      if (query.provider_id && item.provider_id !== query.provider_id) return false;
      if (query.free_type && item.free_type !== query.free_type) return false;
      if (query.region && !item.regions.includes(query.region)) return false;
      if (query.capability && !item.capabilities.includes(query.capability)) return false;
      if (query.verification_status && item.verification_status !== query.verification_status) {
        return false;
      }
      return true;
    })
    .slice(query.offset, query.offset + Math.min(Math.max(query.limit, 1), 200));
}

export function formatTimestamp(value: string | null, locale: string): string {
  if (!value) return "";
  const parsed = new Date(value);
  if (Number.isNaN(parsed.getTime())) return "";
  return new Intl.DateTimeFormat(locale, {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    timeZone: "UTC",
  }).format(parsed);
}
