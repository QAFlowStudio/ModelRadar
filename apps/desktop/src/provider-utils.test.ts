import { describe, expect, it } from "vitest";
import {
  applyStreamEvent,
  connectionStatusKey,
  emptyStreamState,
  errorCategoryKey,
  validateBaseUrl,
} from "./provider-utils";
import type { StreamEvent } from "./types";

describe("base URL validation", () => {
  it("requires HTTPS for public providers", () => {
    expect(validateBaseUrl("https://api.openai.com/v1", false)).toBeNull();
    expect(validateBaseUrl("http://api.example.com/v1", false)).toBe("https_required");
  });

  it("allows localhost HTTP only with explicit opt-in", () => {
    expect(validateBaseUrl("http://127.0.0.1:11434/v1", false)).toBe("https_required");
    expect(validateBaseUrl("http://127.0.0.1:11434/v1", true)).toBeNull();
  });

  it("rejects private, metadata, credential-bearing and query URLs", () => {
    for (const url of [
      "https://10.0.0.2/v1",
      "https://169.254.169.254/latest",
      "https://model.internal/v1",
      "https://user:pass@api.example.com/v1",
      "https://api.example.com/v1?key=secret",
    ]) {
      expect(validateBaseUrl(url, true)).not.toBeNull();
    }
  });
});

describe("streaming state machine", () => {
  it("accumulates deltas and completes", () => {
    const events: StreamEvent[] = [
      { type: "started", request_id: "r1" },
      { type: "delta", request_id: "r1", text: "Hel" },
      { type: "delta", request_id: "r1", text: "lo" },
      { type: "completed", request_id: "r1" },
    ];
    const state = events.reduce(applyStreamEvent, emptyStreamState());
    expect(state.text).toBe("Hello");
    expect(state.status).toBe("completed");
    expect(state.errorMessage).toBeNull();
  });

  it("stops on cancellation and records failure without claiming free quota exhaustion", () => {
    const cancelled = applyStreamEvent(emptyStreamState(), {
      type: "cancelled",
      request_id: "r1",
    });
    expect(cancelled.status).toBe("cancelled");

    const failed = applyStreamEvent(emptyStreamState(), {
      type: "failed",
      request_id: "r1",
      error: {
        category: "authentication",
        retryable: false,
        user_message: "Provider rejected the API key or authentication header.",
        safe_diagnostic: "http_401_authentication_failed",
      },
    });
    expect(failed.status).toBe("failed");
    expect(failed.errorMessage).not.toContain("free");
    expect(errorCategoryKey("authentication")).toBe("chat.errors.authentication");
  });
});

describe("connection status mapping", () => {
  it("maps all statuses to translation keys", () => {
    expect(connectionStatusKey("connected")).toBe("providers.testStatus.connected");
    expect(connectionStatusKey("rate_limited")).toBe("providers.testStatus.rate_limited");
    expect(connectionStatusKey("network_error")).toBe("providers.testStatus.network_error");
  });
});
