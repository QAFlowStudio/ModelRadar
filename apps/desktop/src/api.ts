import { Channel, invoke } from "@tauri-apps/api/core";
import type {
  ActiveModelRef,
  AppInfo,
  CatalogDetail,
  CatalogListItem,
  CatalogQuery,
  CatalogSyncStatus,
  ChatRequest,
  ChatResponse,
  ConnectionStatus,
  LibraryItem,
  LibraryTargetType,
  ProviderConfigDraft,
  ProviderConfigView,
  StreamEvent,
  SyncReport,
} from "./types";

export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("get_app_info");
}

export function catalogList(query: CatalogQuery): Promise<CatalogListItem[]> {
  return invoke<CatalogListItem[]>("catalog_list", { query });
}

export function catalogGetDetail(modelId: string): Promise<CatalogDetail | null> {
  return invoke<CatalogDetail | null>("catalog_get_detail", { modelId });
}

export function catalogSyncStatus(): Promise<CatalogSyncStatus> {
  return invoke<CatalogSyncStatus>("catalog_sync_status");
}

export function catalogSyncNow(): Promise<SyncReport> {
  return invoke<SyncReport>("catalog_sync_now");
}

export function libraryUpsert(item: LibraryItem): Promise<void> {
  return invoke<void>("library_upsert", { item });
}

export function libraryGet(
  targetType: LibraryTargetType,
  targetId: string,
): Promise<LibraryItem | null> {
  return invoke<LibraryItem | null>("library_get", { targetType, targetId });
}

export function libraryListFavorites(): Promise<LibraryItem[]> {
  return invoke<LibraryItem[]>("library_list_favorites");
}

export function providerConfigList(): Promise<ProviderConfigView[]> {
  return invoke<ProviderConfigView[]>("provider_config_list");
}

export function providerConfigSave(
  draft: ProviderConfigDraft,
  apiKey: string,
  enabled: boolean,
): Promise<ProviderConfigView> {
  return invoke<ProviderConfigView>("provider_config_save", { draft, apiKey, enabled });
}

export function providerConfigDelete(configId: string): Promise<void> {
  return invoke<void>("provider_config_delete", { configId });
}

export function providerTestConnection(configId: string): Promise<ConnectionStatus> {
  return invoke<ConnectionStatus>("provider_test_connection", { configId });
}

export function modelGetActive(): Promise<ActiveModelRef | null> {
  return invoke<ActiveModelRef | null>("model_get_active");
}

export function modelSetActive(active: ActiveModelRef): Promise<void> {
  return invoke<void>("model_set_active", { active });
}

export function modelChat(configId: string, request: ChatRequest): Promise<ChatResponse> {
  return invoke<ChatResponse>("model_chat", { configId, request });
}

export async function modelChatStream(
  configId: string,
  request: ChatRequest,
  onEvent: (event: StreamEvent) => void,
): Promise<void> {
  const channel = new Channel<StreamEvent>();
  channel.onmessage = onEvent;
  await invoke<void>("model_chat_stream", { configId, request, channel });
}

export function modelChatCancel(requestId: string): Promise<boolean> {
  return invoke<boolean>("model_chat_cancel", { requestId });
}
