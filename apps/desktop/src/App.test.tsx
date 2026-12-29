// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string) => key,
    i18n: { resolvedLanguage: "en", changeLanguage: vi.fn() },
  }),
}));

vi.mock("./api", () => ({
  getAppInfo: vi.fn(),
  catalogList: vi.fn(),
  catalogGetDetail: vi.fn(),
  catalogSyncStatus: vi.fn(),
  catalogSyncNow: vi.fn(),
  libraryUpsert: vi.fn(),
  libraryGet: vi.fn(),
  libraryListFavorites: vi.fn(),
  providerConfigList: vi.fn(),
  providerConfigSave: vi.fn(),
  providerConfigDelete: vi.fn(),
  providerTestConnection: vi.fn(),
  modelGetActive: vi.fn(),
  modelSetActive: vi.fn(),
  modelChat: vi.fn(),
  modelChatStream: vi.fn(),
  modelChatCancel: vi.fn(),
}));

import * as api from "./api";
import App from "./App";
import type {
  CatalogDetail,
  CatalogListItem,
  CatalogSyncStatus,
  ProviderConfigView,
  StreamEvent,
} from "./types";

const item: CatalogListItem = {
  model_id: "gpt-mini",
  model_name: "GPT Mini",
  provider_id: "openai",
  provider_name: "OpenAI",
  access_option_id: "openai-gpt-mini-api",
  access_type: "api",
  free_type: "unknown",
  verification_status: "unverified",
  service_status: "not_checked",
  regions: [],
  capabilities: ["chat"],
  last_verified_at: null,
};

const syncStatus: CatalogSyncStatus = {
  state: {
    last_successful_sync: null,
    last_error: null,
    last_attempt_at: null,
  },
  catalog_version: 1,
  source_url: "https://qaflowstudio.github.io/ModelRadar/catalog/",
};

const detail: CatalogDetail = {
  model: {
    model_id: "gpt-mini",
    name: "GPT Mini",
    provider_id: "openai",
    description: null,
    capabilities: ["chat"],
    context_window: null,
    input_modalities: ["text"],
    output_modalities: ["text"],
    lifecycle_status: "unknown",
    updated_at: null,
  },
  providers: [],
  access_options: [],
  evidence: [],
};

const config: ProviderConfigView = {
  config_id: "cfg-test-1",
  provider_id: "openai",
  display_name: "My OpenAI",
  base_url: "https://api.openai.com/v1/",
  protocol: "openai_chat",
  enabled: true,
  has_credential: true,
  updated_at: "2026-12-27T00:00:00Z",
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(api.getAppInfo).mockResolvedValue({ name: "ModelRadar", version: "0.1.0", platform: "windows" });
  vi.mocked(api.catalogList).mockResolvedValue([item]);
  vi.mocked(api.catalogGetDetail).mockResolvedValue(detail);
  vi.mocked(api.catalogSyncStatus).mockResolvedValue(syncStatus);
  vi.mocked(api.libraryListFavorites).mockResolvedValue([]);
  vi.mocked(api.libraryGet).mockResolvedValue(null);
  vi.mocked(api.providerConfigList).mockResolvedValue([config]);
  vi.mocked(api.modelGetActive).mockResolvedValue(null);
  vi.mocked(api.modelChatStream).mockImplementation(
    async (_configId: string, request: { request_id: string }, onEvent: (event: StreamEvent) => void) => {
      onEvent({ type: "started", request_id: request.request_id });
      onEvent({ type: "delta", request_id: request.request_id, text: "hello " });
      onEvent({ type: "delta", request_id: request.request_id, text: "world" });
      onEvent({ type: "completed", request_id: request.request_id });
    },
  );
});

afterEach(() => {
  cleanup();
});

describe("desktop App", () => {
  it("renders catalog results with honest unverified / not-free-API warnings", async () => {
    render(<App />);
    expect(await screen.findByText("GPT Mini")).toBeTruthy();
    expect(screen.getByText("catalog.warnings.noEvidence")).toBeTruthy();
    expect(screen.getByText("catalog.warnings.notFreeApi")).toBeTruthy();
    expect(api.catalogList).toHaveBeenCalled();
  });

  it("sends search text to the Rust catalog query", async () => {
    render(<App />);
    await screen.findByText("GPT Mini");
    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "gemini" } });
    await waitFor(() => {
      expect(api.catalogList).toHaveBeenLastCalledWith(
        expect.objectContaining({ text: "gemini" }),
      );
    });
  });

  it("loads detail and library state when a catalog item is selected", async () => {
    render(<App />);
    fireEvent.click(await screen.findByText("GPT Mini"));
    await waitFor(() => {
      expect(api.catalogGetDetail).toHaveBeenCalledWith("gpt-mini");
      expect(api.libraryGet).toHaveBeenCalledWith("model", "gpt-mini");
    });
    expect(await screen.findByText("catalog.detail.evidence")).toBeTruthy();
  });

  it("validates the provider Base URL before saving a credential", async () => {
    render(<App />);
    fireEvent.click(await screen.findByRole("button", { name: "app.nav.providers" }));
    const urlInput = await screen.findByDisplayValue("https://api.openai.com/v1");
    fireEvent.change(urlInput, { target: { value: "https://169.254.169.254/latest/" } });
    fireEvent.click(screen.getByRole("button", { name: "providers.save" }));
    expect(await screen.findByText("providers.validation.blocked_host")).toBeTruthy();
    expect(api.providerConfigSave).not.toHaveBeenCalled();
  });

  it("streams chat output through the mocked Tauri channel and records the transcript", async () => {
    render(<App />);
    fireEvent.click(await screen.findByRole("button", { name: "app.nav.chat" }));
    const modelInput = await screen.findByPlaceholderText("chat.modelId");
    fireEvent.change(modelInput, { target: { value: "gpt-mini" } });
    fireEvent.change(screen.getByPlaceholderText("chat.placeholder"), {
      target: { value: "say hi" },
    });
    fireEvent.click(screen.getByRole("button", { name: "chat.send" }));
    await waitFor(() => expect(api.modelChatStream).toHaveBeenCalledTimes(1));
    expect(await screen.findByText("hello world")).toBeTruthy();
    expect(screen.getByText("say hi")).toBeTruthy();
    expect(api.modelChatStream).toHaveBeenCalledWith(
      "cfg-test-1",
      expect.objectContaining({ model_id: "gpt-mini" }),
      expect.any(Function),
    );
  });
});
