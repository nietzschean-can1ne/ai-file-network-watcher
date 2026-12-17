import { invoke } from "@tauri-apps/api/core";
import type { FileEvent, NetworkEvent, NetworkStats, ProviderInfo, WatchPath, EventStats } from "./types";

export const api = {
  getEvents: (limit = 100, offset = 0) =>
    invoke<FileEvent[]>("get_events", { limit, offset }),

  getEventsByTool: (tool: string, limit = 100, offset = 0) =>
    invoke<FileEvent[]>("get_events_by_tool", { tool, limit, offset }),

  getStats: () =>
    invoke<EventStats>("get_stats"),

  getWatchPaths: () =>
    invoke<WatchPath[]>("get_watch_paths"),

  addWatchPath: (path: string, label?: string) =>
    invoke<void>("add_watch_path", { path, label: label ?? null }),

  removeWatchPath: (path: string) =>
    invoke<void>("remove_watch_path", { path }),

  clearEvents: () =>
    invoke<number>("clear_events"),

  getTools: () =>
    invoke<string[]>("get_tools"),

  // Network
  getNetworkEvents: (limit = 200, offset = 0) =>
    invoke<NetworkEvent[]>("get_network_events", { limit, offset }),

  getNetworkEventsByProvider: (provider: string, limit = 200, offset = 0) =>
    invoke<NetworkEvent[]>("get_network_events_by_provider", { provider, limit, offset }),

  getNetworkStats: () =>
    invoke<NetworkStats>("get_network_stats"),

  clearNetworkEvents: () =>
    invoke<number>("clear_network_events"),

  getProviders: () =>
    invoke<ProviderInfo[]>("get_providers"),
};
