import { useState, useEffect } from "react";
import { Plus, Trash2, FolderOpen, AlertTriangle } from "lucide-react";
import type { WatchPath } from "../types";
import { api } from "../api";
import styles from "./SettingsPanel.module.css";

interface Props {
  onPathsChanged: () => void;
}

export function SettingsPanel({ onPathsChanged }: Props) {
  const [paths, setPaths] = useState<WatchPath[]>([]);
  const [newPath, setNewPath] = useState("");
  const [newLabel, setNewLabel] = useState("");
  const [adding, setAdding] = useState(false);
  const [clearing, setClearing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const load = async () => {
    const p = await api.getWatchPaths();
    setPaths(p);
  };

  useEffect(() => { load(); }, []);

  const notify = (msg: string, isError = false) => {
    if (isError) { setError(msg); setSuccess(null); }
    else { setSuccess(msg); setError(null); }
    setTimeout(() => { setError(null); setSuccess(null); }, 4000);
  };

  const handleAdd = async () => {
    if (!newPath.trim()) return;
    setAdding(true);
    try {
      await api.addWatchPath(newPath.trim(), newLabel.trim() || undefined);
      setNewPath("");
      setNewLabel("");
      await load();
      onPathsChanged();
      notify("Watch path added.");
    } catch (e) {
      notify(String(e), true);
    } finally {
      setAdding(false);
    }
  };

  const handleRemove = async (path: string) => {
    try {
      await api.removeWatchPath(path);
      await load();
      onPathsChanged();
      notify("Watch path removed.");
    } catch (e) {
      notify(String(e), true);
    }
  };

  const handleClear = async () => {
    if (!window.confirm("Delete all recorded file events? This cannot be undone.")) return;
    setClearing(true);
    try {
      const count = await api.clearEvents();
      onPathsChanged();
      notify(`Cleared ${count.toLocaleString()} file events.`);
    } catch (e) {
      notify(String(e), true);
    } finally {
      setClearing(false);
    }
  };

  const handleClearNetwork = async () => {
    if (!window.confirm("Delete all recorded network events? This cannot be undone.")) return;
    try {
      const count = await api.clearNetworkEvents();
      onPathsChanged();
      notify(`Cleared ${count.toLocaleString()} network events.`);
    } catch (e) {
      notify(String(e), true);
    }
  };

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <h1 className={styles.title}>Settings</h1>
      </div>

      <div className={styles.body}>
        {error && (
          <div className={styles.banner} style={{ borderColor: "var(--red)", color: "var(--red)" }}>
            <AlertTriangle size={14} /> {error}
          </div>
        )}
        {success && (
          <div className={styles.banner} style={{ borderColor: "var(--green)", color: "var(--green)" }}>
            {success}
          </div>
        )}

        {/* Add watch path */}
        <section className={styles.section}>
          <h2 className={styles.sectionTitle}>Add Watch Path</h2>
          <div className={styles.addRow}>
            <div className={styles.inputGroup}>
              <FolderOpen size={14} className={styles.inputIcon} />
              <input
                className={styles.input}
                placeholder="Absolute path, e.g. C:\Users\you\.some-ai-tool"
                value={newPath}
                onChange={(e) => setNewPath(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleAdd()}
              />
            </div>
            <input
              className={styles.input}
              style={{ width: 160 }}
              placeholder="Label (optional)"
              value={newLabel}
              onChange={(e) => setNewLabel(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && handleAdd()}
            />
            <button
              className={styles.addBtn}
              onClick={handleAdd}
              disabled={adding || !newPath.trim()}
            >
              <Plus size={14} />
              {adding ? "Adding…" : "Add"}
            </button>
          </div>
        </section>

        {/* Watch paths list */}
        <section className={styles.section}>
          <h2 className={styles.sectionTitle}>
            Watched Paths
            <span className={styles.count}>{paths.length}</span>
          </h2>
          {paths.length === 0 && (
            <div className={styles.empty}>No paths being watched yet.</div>
          )}
          <div className={styles.pathList}>
            {paths.map((p) => (
              <div key={p.id} className={styles.pathRow}>
                <div className={styles.pathInfo}>
                  <span className={styles.pathText}>{p.path}</span>
                  {p.label && <span className={styles.pathLabel}>{p.label}</span>}
                </div>
                <button
                  className={styles.removeBtn}
                  onClick={() => handleRemove(p.path)}
                  title="Remove"
                >
                  <Trash2 size={13} />
                </button>
              </div>
            ))}
          </div>
        </section>

        {/* Danger zone */}
        <section className={styles.section}>
          <h2 className={styles.sectionTitle} style={{ color: "var(--red)" }}>Danger Zone</h2>
          <div className={styles.dangerCard}>
            <div>
              <div className={styles.dangerTitle}>Clear File Events</div>
              <div className={styles.dangerDesc}>Permanently deletes all recorded file events from the database.</div>
            </div>
            <button className={styles.clearBtn} onClick={handleClear} disabled={clearing}>
              {clearing ? "Clearing…" : "Clear File Events"}
            </button>
          </div>
          <div className={styles.dangerCard} style={{ marginTop: 10 }}>
            <div>
              <div className={styles.dangerTitle}>Clear Network Events</div>
              <div className={styles.dangerDesc}>Permanently deletes all recorded network/API call events from the database.</div>
            </div>
            <button className={styles.clearBtn} onClick={handleClearNetwork}>
              Clear Network Events
            </button>
          </div>
        </section>
      </div>
    </div>
  );
}
