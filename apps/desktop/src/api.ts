import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  CatalogDetail,
  CatalogListItem,
  CatalogQuery,
  CatalogSyncStatus,
  LibraryItem,
  LibraryTargetType,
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
