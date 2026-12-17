import { useState, useEffect, useCallback, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { Activity, BarChart2, Settings, Radio, Wifi } from "lucide-react";
import type { FileEvent, NetworkEvent, NetworkStats, ProviderInfo, EventStats, Tab } from "./types";
import { api } from "./api";
import { Feed } from "./components/Feed";
import { NetworkFeed } from "./components/NetworkFeed";
import { Stats } from "./components/Stats";
import { SettingsPanel } from "./components/SettingsPanel";
import styles from "./App.module.css";

export default function App() {
  const [tab, setTab] = useState<Tab>("feed");

  // File events
  const [events, setEvents] = useState<FileEvent[]>([]);
  const [stats, setStats] = useState<EventStats | null>(null);
  const [tools, setTools] = useState<string[]>([]);
  const [filterTool, setFilterTool] = useState<string>("all");
  const [fileLiveCount, setFileLiveCount] = useState(0);

  // Network events
  const [netEvents, setNetEvents] = useState<NetworkEvent[]>([]);
  const [netStats, setNetStats] = useState<NetworkStats | null>(null);
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [filterProvider, setFilterProvider] = useState<string>("all");
  const [netLiveCount, setNetLiveCount] = useState(0);

  const [loading, setLoading] = useState(true);
  const unlistenFile = useRef<(() => void) | null>(null);
  const unlistenNet = useRef<(() => void) | null>(null);

  const loadData = useCallback(async () => {
    try {
      const [evts, st, tls, nevts, nst, provs] = await Promise.all([
        filterTool === "all" ? api.getEvents(200) : api.getEventsByTool(filterTool, 200),
        api.getStats(),
        api.getTools(),
        filterProvider === "all" ? api.getNetworkEvents(200) : api.getNetworkEventsByProvider(filterProvider, 200),
        api.getNetworkStats(),
        api.getProviders(),
      ]);
      setEvents(evts);
      setStats(st);
      setTools(tls);
      setNetEvents(nevts);
      setNetStats(nst);
      setProviders(provs);
    } finally {
      setLoading(false);
    }
  }, [filterTool, filterProvider]);

  useEffect(() => { loadData(); }, [loadData]);

  // Live file event subscription
  useEffect(() => {
    listen<FileEvent>("file-event", (e) => {
      setFileLiveCount((n) => n + 1);
      setEvents((prev) => {
        if (filterTool !== "all" && e.payload.tool !== filterTool) return prev;
        return [e.payload, ...prev].slice(0, 500);
      });
      setStats((prev) => prev ? { ...prev, total: prev.total + 1, recent_count_1h: prev.recent_count_1h + 1 } : prev);
    }).then((fn) => { unlistenFile.current = fn; });
    return () => unlistenFile.current?.();
  }, [filterTool]);

  // Live network event subscription
  useEffect(() => {
    listen<NetworkEvent>("network-event", (e) => {
      setNetLiveCount((n) => n + 1);
      setNetEvents((prev) => {
        if (filterProvider !== "all" && e.payload.provider !== filterProvider) return prev;
        return [e.payload, ...prev].slice(0, 500);
      });
      setNetStats((prev) => prev ? { ...prev, total_calls: prev.total_calls + 1, recent_count_1h: prev.recent_count_1h + 1 } : prev);
    }).then((fn) => { unlistenNet.current = fn; });
    return () => unlistenNet.current?.();
  }, [filterProvider]);

  const totalLive = fileLiveCount + netLiveCount;

  return (
    <div className={styles.app}>
      <aside className={styles.sidebar}>
        <div className={styles.logo}>
          <Radio size={22} color="#7c6af7" />
          <span>AI Monitor</span>
        </div>

        <nav className={styles.nav}>
          <button
            className={`${styles.navItem} ${tab === "feed" ? styles.active : ""}`}
            onClick={() => setTab("feed")}
          >
            <Activity size={16} />
            <span>File Events</span>
            {fileLiveCount > 0 && (
              <span className={styles.badge}>{fileLiveCount > 999 ? "999+" : fileLiveCount}</span>
            )}
          </button>
          <button
            className={`${styles.navItem} ${tab === "network" ? styles.active : ""}`}
            onClick={() => setTab("network")}
          >
            <Wifi size={16} />
            <span>Network</span>
            {netLiveCount > 0 && (
              <span className={styles.badge} style={{ background: "var(--green)" }}>
                {netLiveCount > 999 ? "999+" : netLiveCount}
              </span>
            )}
          </button>
          <button
            className={`${styles.navItem} ${tab === "stats" ? styles.active : ""}`}
            onClick={() => setTab("stats")}
          >
            <BarChart2 size={16} />
            <span>Stats</span>
          </button>
          <button
            className={`${styles.navItem} ${tab === "settings" ? styles.active : ""}`}
            onClick={() => setTab("settings")}
          >
            <Settings size={16} />
            <span>Settings</span>
          </button>
        </nav>

        {(stats || netStats) && (
          <div className={styles.sidebarStats}>
            {stats && (
              <>
                <div className={styles.statItem}>
                  <span className={styles.statLabel}>File events</span>
                  <span className={styles.statValue}>{stats.total.toLocaleString()}</span>
                </div>
                <div className={styles.statItem}>
                  <span className={styles.statLabel}>Tools seen</span>
                  <span className={styles.statValue}>{stats.by_tool.length}</span>
                </div>
              </>
            )}
            {netStats && (
              <>
                <div className={styles.statItem}>
                  <span className={styles.statLabel}>API calls</span>
                  <span className={styles.statValue}>{netStats.total_calls.toLocaleString()}</span>
                </div>
                <div className={styles.statItem}>
                  <span className={styles.statLabel}>Providers</span>
                  <span className={styles.statValue}>{netStats.by_provider.length}</span>
                </div>
              </>
            )}
          </div>
        )}
      </aside>

      <main className={styles.main}>
        {tab === "feed" && (
          <Feed
            events={events}
            tools={tools}
            filterTool={filterTool}
            onFilterChange={setFilterTool}
            loading={loading}
            onRefresh={loadData}
          />
        )}
        {tab === "network" && (
          <NetworkFeed
            events={netEvents}
            providers={providers}
            stats={netStats}
            filterProvider={filterProvider}
            onFilterChange={setFilterProvider}
            loading={loading}
            onRefresh={loadData}
            liveCount={netLiveCount}
          />
        )}
        {tab === "stats" && <Stats stats={stats} loading={loading} />}
        {tab === "settings" && <SettingsPanel onPathsChanged={loadData} />}
      </main>
    </div>
  );
}
