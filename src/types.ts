export interface FileEvent {
  id: string;
  path: string;
  tool: string;
  event_type: "create" | "modify" | "delete" | "other";
  timestamp: string;
  size_bytes: number | null;
}

export interface NetworkEvent {
  id: string;
  provider: string;
  tool: string;
  host: string;
  method: string;
  path: string;
  status_code: number | null;
  request_bytes: number | null;
  response_bytes: number | null;
  duration_ms: number | null;
  timestamp: string;
}

export interface ProviderInfo {
  name: string;
  color: string;
}

export interface WatchPath {
  id: number;
  path: string;
  label: string | null;
  enabled: boolean;
}

export interface ToolCount {
  tool: string;
  count: number;
}

export interface EventTypeCount {
  event_type: string;
  count: number;
}

export interface EventStats {
  total: number;
  by_tool: ToolCount[];
  by_event_type: EventTypeCount[];
  recent_count_1h: number;
}

export interface ProviderCount {
  provider: string;
  count: number;
  request_bytes: number;
  response_bytes: number;
}

export interface NetworkStats {
  total_calls: number;
  total_request_bytes: number;
  total_response_bytes: number;
  by_provider: ProviderCount[];
  recent_count_1h: number;
}

export type Tab = "feed" | "network" | "stats" | "settings";
