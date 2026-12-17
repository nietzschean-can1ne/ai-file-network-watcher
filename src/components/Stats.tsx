import type { EventStats } from "../types";
import styles from "./Stats.module.css";

interface Props {
  stats: EventStats | null;
  loading: boolean;
}

const EVENT_COLORS: Record<string, string> = {
  create: "#4ade80",
  modify: "#60a5fa",
  delete: "#f87171",
  other:  "#fbbf24",
};

export function Stats({ stats, loading }: Props) {
  if (loading || !stats) {
    return <div className={styles.empty}>Loading stats…</div>;
  }

  const maxCount = Math.max(...stats.by_tool.map((t) => t.count), 1);

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <h1 className={styles.title}>Statistics</h1>
      </div>

      <div className={styles.body}>
        {/* Summary cards */}
        <div className={styles.cards}>
          <div className={styles.card}>
            <div className={styles.cardValue}>{stats.total.toLocaleString()}</div>
            <div className={styles.cardLabel}>Total Events</div>
          </div>
          <div className={styles.card}>
            <div className={styles.cardValue}>{stats.recent_count_1h}</div>
            <div className={styles.cardLabel}>Last Hour</div>
          </div>
          <div className={styles.card}>
            <div className={styles.cardValue}>{stats.by_tool.length}</div>
            <div className={styles.cardLabel}>Tools Active</div>
          </div>
          <div className={styles.card}>
            <div className={styles.cardValue}>
              {stats.by_event_type.find((e) => e.event_type === "create")?.count ?? 0}
            </div>
            <div className={styles.cardLabel}>Files Created</div>
          </div>
        </div>

        <div className={styles.panels}>
          {/* Events by tool bar chart */}
          <div className={styles.panel}>
            <h2 className={styles.panelTitle}>Activity by Tool</h2>
            <div className={styles.barList}>
              {stats.by_tool.length === 0 && (
                <div className={styles.emptyPanel}>No data yet</div>
              )}
              {stats.by_tool.map((t) => (
                <div key={t.tool} className={styles.barRow}>
                  <div className={styles.barLabel}>{t.tool}</div>
                  <div className={styles.barTrack}>
                    <div
                      className={styles.barFill}
                      style={{ width: `${(t.count / maxCount) * 100}%` }}
                    />
                  </div>
                  <div className={styles.barCount}>{t.count.toLocaleString()}</div>
                </div>
              ))}
            </div>
          </div>

          {/* Event types breakdown */}
          <div className={styles.panel}>
            <h2 className={styles.panelTitle}>Event Types</h2>
            <div className={styles.typeList}>
              {stats.by_event_type.map((e) => (
                <div key={e.event_type} className={styles.typeRow}>
                  <span
                    className={styles.typeDot}
                    style={{ background: EVENT_COLORS[e.event_type] ?? "var(--yellow)" }}
                  />
                  <span className={styles.typeName}>{e.event_type}</span>
                  <span className={styles.typeCount}>{e.count.toLocaleString()}</span>
                </div>
              ))}
              {stats.by_event_type.length === 0 && (
                <div className={styles.emptyPanel}>No data yet</div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
