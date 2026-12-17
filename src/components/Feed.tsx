import { RefreshCw, Filter } from "lucide-react";
import { formatDistanceToNow } from "date-fns";
import type { FileEvent } from "../types";
import styles from "./Feed.module.css";

interface Props {
  events: FileEvent[];
  tools: string[];
  filterTool: string;
  onFilterChange: (tool: string) => void;
  loading: boolean;
  onRefresh: () => void;
}

const EVENT_COLORS: Record<string, string> = {
  create: "var(--green)",
  modify: "var(--blue)",
  delete: "var(--red)",
  other:  "var(--yellow)",
};

export function Feed({ events, tools, filterTool, onFilterChange, loading, onRefresh }: Props) {
  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <h1 className={styles.title}>Event Feed</h1>
        <div className={styles.controls}>
          <div className={styles.filterWrap}>
            <Filter size={14} />
            <select
              className={styles.select}
              value={filterTool}
              onChange={(e) => onFilterChange(e.target.value)}
            >
              <option value="all">All tools</option>
              {tools.map((t) => (
                <option key={t} value={t}>{t}</option>
              ))}
            </select>
          </div>
          <button className={styles.refreshBtn} onClick={onRefresh} title="Refresh">
            <RefreshCw size={14} className={loading ? styles.spin : ""} />
          </button>
        </div>
      </div>

      <div className={styles.table}>
        <div className={styles.tableHead}>
          <div className={styles.col} style={{ width: 80 }}>Type</div>
          <div className={styles.col} style={{ width: 120 }}>Tool</div>
          <div className={styles.col} style={{ flex: 1 }}>Path</div>
          <div className={styles.col} style={{ width: 130 }}>When</div>
          <div className={styles.col} style={{ width: 80, textAlign: "right" }}>Size</div>
        </div>

        <div className={styles.tableBody}>
          {loading && events.length === 0 && (
            <div className={styles.empty}>Loading events…</div>
          )}
          {!loading && events.length === 0 && (
            <div className={styles.empty}>
              No events yet. The monitor is running and watching for AI tool activity.
            </div>
          )}
          {events.map((ev) => (
            <div key={ev.id} className={styles.row}>
              <div className={styles.col} style={{ width: 80 }}>
                <span
                  className={styles.badge}
                  style={{ background: EVENT_COLORS[ev.event_type] ?? "var(--yellow)" }}
                >
                  {ev.event_type}
                </span>
              </div>
              <div className={styles.col} style={{ width: 120 }}>
                <span className={styles.tool}>{ev.tool}</span>
              </div>
              <div className={styles.col} style={{ flex: 1 }}>
                <span className={styles.path} title={ev.path}>{ev.path}</span>
              </div>
              <div className={styles.col} style={{ width: 130, color: "var(--text-secondary)", fontSize: 12 }}>
                {formatDistanceToNow(new Date(ev.timestamp), { addSuffix: true })}
              </div>
              <div className={styles.col} style={{ width: 80, textAlign: "right", color: "var(--text-secondary)", fontSize: 12 }}>
                {ev.size_bytes != null ? formatBytes(ev.size_bytes) : "—"}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}
