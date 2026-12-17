import { RefreshCw, Filter, Wifi } from "lucide-react";
import { formatDistanceToNow } from "date-fns";
import type { NetworkEvent, ProviderInfo, NetworkStats } from "../types";
import styles from "./NetworkFeed.module.css";

interface Props {
  events: NetworkEvent[];
  providers: ProviderInfo[];
  stats: NetworkStats | null;
  filterProvider: string;
  onFilterChange: (p: string) => void;
  loading: boolean;
  onRefresh: () => void;
  liveCount: number;
}

function formatBytes(bytes: number | null): string {
  if (bytes == null) return "—";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

function statusColor(code: number | null): string {
  if (code == null) return "var(--text-secondary)";
  if (code < 300) return "var(--green)";
  if (code < 400) return "var(--yellow)";
  return "var(--red)";
}

export function NetworkFeed({
  events, providers, stats, filterProvider,
  onFilterChange, loading, onRefresh, liveCount,
}: Props) {
  const providerColor = (name: string) =>
    providers.find(p => p.name === name)?.color ?? "#7c6af7";

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <div className={styles.headerLeft}>
          <Wifi size={18} color="#7c6af7" />
          <h1 className={styles.title}>Network Activity</h1>
          {liveCount > 0 && (
            <span className={styles.liveBadge}>{liveCount} live</span>
          )}
        </div>
        <div className={styles.controls}>
          <div className={styles.filterWrap}>
            <Filter size={14} />
            <select
              className={styles.select}
              value={filterProvider}
              onChange={(e) => onFilterChange(e.target.value)}
            >
              <option value="all">All providers</option>
              {providers.map((p) => (
                <option key={p.name} value={p.name}>{p.name}</option>
              ))}
            </select>
          </div>
          <button className={styles.refreshBtn} onClick={onRefresh} title="Refresh">
            <RefreshCw size={14} className={loading ? styles.spin : ""} />
          </button>
        </div>
      </div>

      {/* Summary strip */}
      {stats && (
        <div className={styles.summaryStrip}>
          <div className={styles.summaryItem}>
            <span className={styles.summaryVal}>{stats.total_calls.toLocaleString()}</span>
            <span className={styles.summaryLabel}>Total calls</span>
          </div>
          <div className={styles.summaryItem}>
            <span className={styles.summaryVal}>{stats.recent_count_1h}</span>
            <span className={styles.summaryLabel}>Last hour</span>
          </div>
          <div className={styles.summaryItem}>
            <span className={styles.summaryVal}>{formatBytes(stats.total_request_bytes)}</span>
            <span className={styles.summaryLabel}>Sent</span>
          </div>
          <div className={styles.summaryItem}>
            <span className={styles.summaryVal}>{formatBytes(stats.total_response_bytes)}</span>
            <span className={styles.summaryLabel}>Received</span>
          </div>
          <div className={styles.summaryItem}>
            <span className={styles.summaryVal}>{stats.by_provider.length}</span>
            <span className={styles.summaryLabel}>Providers</span>
          </div>
        </div>
      )}

      {/* Provider pills */}
      {stats && stats.by_provider.length > 0 && (
        <div className={styles.providerBar}>
          {stats.by_provider.map((p) => (
            <button
              key={p.provider}
              className={`${styles.providerPill} ${filterProvider === p.provider ? styles.pillActive : ""}`}
              style={{ "--pill-color": providerColor(p.provider) } as React.CSSProperties}
              onClick={() => onFilterChange(filterProvider === p.provider ? "all" : p.provider)}
            >
              <span className={styles.pillDot} style={{ background: providerColor(p.provider) }} />
              {p.provider}
              <span className={styles.pillCount}>{p.count}</span>
            </button>
          ))}
        </div>
      )}

      {/* Table */}
      <div className={styles.table}>
        <div className={styles.tableHead}>
          <div className={styles.col} style={{ width: 110 }}>Provider</div>
          <div className={styles.col} style={{ width: 110 }}>Tool</div>
          <div className={styles.col} style={{ flex: 1 }}>Host</div>
          <div className={styles.col} style={{ width: 70 }}>Method</div>
          <div className={styles.col} style={{ width: 60, textAlign: "right" }}>Status</div>
          <div className={styles.col} style={{ width: 80, textAlign: "right" }}>↑ Sent</div>
          <div className={styles.col} style={{ width: 80, textAlign: "right" }}>↓ Recv</div>
          <div className={styles.col} style={{ width: 130 }}>When</div>
        </div>

        <div className={styles.tableBody}>
          {loading && events.length === 0 && (
            <div className={styles.empty}>Loading network events…</div>
          )}
          {!loading && events.length === 0 && (
            <div className={styles.empty}>
              No network events yet. The monitor polls active TCP connections to known LLM providers every 3 seconds.
            </div>
          )}
          {events.map((ev) => (
            <div key={ev.id} className={styles.row}>
              <div className={styles.col} style={{ width: 110 }}>
                <span
                  className={styles.providerTag}
                  style={{ background: `${providerColor(ev.provider)}22`, color: providerColor(ev.provider) }}
                >
                  {ev.provider}
                </span>
              </div>
              <div className={styles.col} style={{ width: 110 }}>
                <span className={styles.toolTag}>{ev.tool}</span>
              </div>
              <div className={styles.col} style={{ flex: 1 }}>
                <span className={styles.host} title={ev.host + ev.path}>
                  {ev.host}
                </span>
              </div>
              <div className={styles.col} style={{ width: 70 }}>
                <span className={styles.method}>{ev.method}</span>
              </div>
              <div className={styles.col} style={{ width: 60, textAlign: "right" }}>
                {ev.status_code != null ? (
                  <span style={{ color: statusColor(ev.status_code), fontWeight: 600, fontSize: 12 }}>
                    {ev.status_code}
                  </span>
                ) : (
                  <span style={{ color: "var(--text-secondary)", fontSize: 12 }}>—</span>
                )}
              </div>
              <div className={styles.col} style={{ width: 80, textAlign: "right", fontSize: 12, color: "var(--text-secondary)" }}>
                {formatBytes(ev.request_bytes)}
              </div>
              <div className={styles.col} style={{ width: 80, textAlign: "right", fontSize: 12, color: "var(--text-secondary)" }}>
                {formatBytes(ev.response_bytes)}
              </div>
              <div className={styles.col} style={{ width: 130, fontSize: 12, color: "var(--text-secondary)" }}>
                {formatDistanceToNow(new Date(ev.timestamp), { addSuffix: true })}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
