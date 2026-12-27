import type { ConnectionStatus, StreamEvent } from "./types";

export type StreamViewState = {
  text: string;
  status: "idle" | "streaming" | "completed" | "cancelled" | "failed";
  errorMessage: string | null;
  usage: string | null;
};

export function emptyStreamState(): StreamViewState {
  return { text: "", status: "idle", errorMessage: null, usage: null };
}

const BLOCKED_HOSTS = /^(10\.|192\.168\.|169\.254\.|0\.|127\.|172\.(1[6-9]|2\d|3[01])\.)/;

/** Client-side mirror of Rust base URL validation for immediate form feedback. */
export function validateBaseUrl(raw: string, allowLocalHttp: boolean): string | null {
  let url: URL;
  try {
    url = new URL(raw.trim());
  } catch {
    return "invalid_url";
  }
  const host = url.hostname.toLowerCase();
  const isLocal = host === "localhost" || host === "127.0.0.1" || host === "[::1]";
  if (url.protocol !== "https:" && !(url.protocol === "http:" && allowLocalHttp && isLocal)) {
    return "https_required";
  }
  if (url.username || url.password || url.search || url.hash) {
    return "unsafe_url";
  }
  const explicitlyAllowedLocal = allowLocalHttp && isLocal;
  if (
    !explicitlyAllowedLocal &&
    (BLOCKED_HOSTS.test(host) || host.endsWith(".local") || host.endsWith(".internal"))
  ) {
    return "blocked_host";
  }
  return null;
}

export function applyStreamEvent(state: StreamViewState, event: StreamEvent): StreamViewState {
  switch (event.type) {
    case "started":
      return { ...state, status: "streaming", errorMessage: null };
    case "delta":
      return { ...state, text: state.text + event.text };
    case "usage":
      return {
        ...state,
        usage: `${event.usage.prompt_tokens ?? "?"} / ${event.usage.completion_tokens ?? "?"}`,
      };
    case "completed":
      return { ...state, status: "completed" };
    case "cancelled":
      return { ...state, status: "cancelled" };
    case "failed":
      return { ...state, status: "failed", errorMessage: event.error.user_message };
  }
}

export function connectionStatusKey(status: ConnectionStatus): string {
  switch (status) {
    case "connected":
      return "providers.testStatus.connected";
    case "authentication_failed":
      return "providers.testStatus.authentication_failed";
    case "forbidden":
      return "providers.testStatus.forbidden";
    case "not_found":
      return "providers.testStatus.not_found";
    case "rate_limited":
      return "providers.testStatus.rate_limited";
    case "server_error":
      return "providers.testStatus.server_error";
    case "timeout":
      return "providers.testStatus.timeout";
    case "network_error":
      return "providers.testStatus.network_error";
  }
}

export function errorCategoryKey(category: string): string {
  switch (category) {
    case "authentication":
      return "chat.errors.authentication";
    case "forbidden":
      return "chat.errors.forbidden";
    case "rate_limited":
      return "chat.errors.rate_limited";
    case "server":
      return "chat.errors.server";
    case "timeout":
      return "chat.errors.timeout";
    case "network":
      return "chat.errors.network";
    case "credential_unavailable":
      return "chat.errors.credential_unavailable";
    case "cancelled":
      return "chat.errors.cancelled";
    default:
      return "chat.errors.invalid_config";
  }
}
