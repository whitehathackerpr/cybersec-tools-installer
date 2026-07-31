import { useEffect, useMemo, useState } from "react";

type Plugin = {
  id: string;
  name: string;
  category: string;
  description: string;
  version?: string;
  installed?: boolean;
  tags?: string[];
};

type Workflow = {
  id: string;
  name: string;
  description: string;
  bundled: boolean;
};

type Settings = {
  data_dir: string;
  config_dir: string;
  require_signature: boolean;
  has_docker: boolean;
  has_podman: boolean;
};

type Tab = "library" | "workflows" | "settings" | "ai" | "reports" | "marketplace";

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke: inv } = await import("@tauri-apps/api/core");
  return inv<T>(cmd, args);
}

export default function App() {
  const [tab, setTab] = useState<Tab>("library");
  const [plugins, setPlugins] = useState<Plugin[]>([]);
  const [workflows, setWorkflows] = useState<Workflow[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("all");
  const [selected, setSelected] = useState<Plugin | null>(null);
  const [selectedWf, setSelectedWf] = useState<Workflow | null>(null);
  const [wfTarget, setWfTarget] = useState("example.com");
  const [log, setLog] = useState("Ready.");
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const [busy, setBusy] = useState(false);

  const refreshPlugins = async () => {
    try {
      const list = await invoke<Plugin[]>("list_plugins");
      setPlugins(list);
      setLog(`Loaded ${list.length} plugins from core.`);
    } catch (e) {
      setLog(`Core unavailable (${e}). Open via tauri dev for live data.`);
      setPlugins([]);
    }
  };

  useEffect(() => {
    refreshPlugins();
  }, []);

  useEffect(() => {
    if (tab === "workflows") {
      invoke<Workflow[]>("list_workflows")
        .then(setWorkflows)
        .catch((e) => setLog(String(e)));
    }
    if (tab === "settings") {
      invoke<Settings>("get_settings")
        .then(setSettings)
        .catch((e) => setLog(String(e)));
      invoke<string>("doctor")
        .catch(() => undefined);
      invoke<{ summary: string; json: string; ok: boolean }>("doctor")
        .then((d) => setLog(d.summary))
        .catch((e) => setLog(String(e)));
    }
  }, [tab]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const categories = useMemo(() => {
    const s = new Set(plugins.map((p) => p.category));
    return ["all", ...Array.from(s).sort()];
  }, [plugins]);

  const filtered = useMemo(() => {
    const q = query.toLowerCase();
    return plugins.filter((p) => {
      if (category !== "all" && p.category !== category) return false;
      return (
        p.id.includes(q) ||
        p.name.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q) ||
        p.category.includes(q)
      );
    });
  }, [plugins, query, category]);

  const runInstall = async (id: string) => {
    setBusy(true);
    setLog(`Installing ${id}…`);
    try {
      const r = await invoke<{ status: string; method: string; message: string }>("install_plugin", {
        id,
      });
      setLog(`[${r.status}] ${id} via ${r.method} — ${r.message}`);
      await refreshPlugins();
    } catch (e) {
      setLog(String(e));
    } finally {
      setBusy(false);
    }
  };

  const runVerify = async (id: string) => {
    setBusy(true);
    try {
      const [ok, ver] = await invoke<[boolean, string | null]>("verify_plugin", { id });
      setLog(ok ? `Verified ${id}${ver ? ` (${ver})` : ""}` : `Verify failed for ${id}`);
    } catch (e) {
      setLog(String(e));
    } finally {
      setBusy(false);
    }
  };

  const runRemove = async (id: string) => {
    setBusy(true);
    try {
      const r = await invoke<{ status: string; message: string }>("remove_plugin", { id });
      setLog(`[${r.status}] ${id} — ${r.message}`);
      await refreshPlugins();
    } catch (e) {
      setLog(String(e));
    } finally {
      setBusy(false);
    }
  };

  const runWf = async (dry: boolean) => {
    if (!selectedWf) return;
    setBusy(true);
    setLog(`${dry ? "Dry-run" : "Running"} ${selectedWf.id}…`);
    try {
      const out = await invoke<string>("run_workflow", {
        name: selectedWf.id,
        dryRun: dry,
        vars: { target: wfTarget, hash: "5f4dcc3b5aa765d61d8327deb882cf99" },
      });
      setLog(out);
    } catch (e) {
      setLog(String(e));
    } finally {
      setBusy(false);
    }
  };

  const termBody = (text: string) => (
    <pre>
      {text}
      <span className="cursor" aria-hidden />
    </pre>
  );

  return (
    <div className={`shell theme-${theme}`}>
      <aside className="sidebar">
        <div className="brand-block">
          <div className="brand">CyberSec OS</div>
          <div className={`brand-status ${busy ? "busy" : "ready"}`}>
            {busy ? "SYS.BUSY" : "SYS.READY"} // OPERATOR
          </div>
        </div>
        <nav>
          {(
            [
              ["library", "Library"],
              ["workflows", "Workflows"],
              ["settings", "Settings"],
              ["ai", "AI"],
              ["reports", "Reports"],
              ["marketplace", "Marketplace"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              className={`nav ${tab === id ? "active" : ""}`}
              onClick={() => setTab(id)}
            >
              [ {label} ]
            </button>
          ))}
        </nav>
        <button className="theme-toggle" onClick={() => setTheme(theme === "dark" ? "light" : "dark")}>
          {theme === "dark" ? "Theme // Light" : "Theme // Dark"}
        </button>
      </aside>
      <main className="main">
        <header className="topbar">
          <input
            className="search"
            placeholder="search tools // ctrl+k"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          {tab === "library" && (
            <select value={category} onChange={(e) => setCategory(e.target.value)}>
              {categories.map((c) => (
                <option key={c} value={c}>
                  {c}
                </option>
              ))}
            </select>
          )}
          <button onClick={() => setPaletteOpen(true)}>Palette</button>
        </header>

        {tab === "library" && (
          <section className="content">
            <div className="panel list">
              <h2>Tool library</h2>
              <ul>
                {filtered.map((p) => (
                  <li key={p.id}>
                    <button onClick={() => setSelected(p)}>
                      <strong>
                        {p.name}
                        <span className={`status-dot ${p.installed ? "on" : ""}`} title={p.installed ? "installed" : "not installed"} />
                      </strong>
                      <span>{p.category}</span>
                      <em>{p.description}</em>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
            <div className="panel detail">
              <h2>{selected?.name ?? "Select a tool"}</h2>
              {selected && (
                <>
                  <p>{selected.description}</p>
                  <p className="muted">
                    {selected.id} · v{selected.version ?? "?"}
                    <span className={`status-chip ${selected.installed ? "ok" : ""}`}>
                      {selected.installed ? "installed" : "missing"}
                    </span>
                  </p>
                  <div className="actions">
                    <button disabled={busy} onClick={() => runInstall(selected.id)}>
                      Install
                    </button>
                    <button disabled={busy} onClick={() => runVerify(selected.id)}>
                      Verify
                    </button>
                    <button disabled={busy} onClick={() => runRemove(selected.id)}>
                      Remove
                    </button>
                  </div>
                  <div className="terminal">
                    <div className="term-title">Activity // Log</div>
                    {termBody(log)}
                  </div>
                </>
              )}
            </div>
          </section>
        )}

        {tab === "workflows" && (
          <section className="content">
            <div className="panel list">
              <h2>Workflows</h2>
              <ul>
                {workflows.map((w) => (
                  <li key={w.id}>
                    <button onClick={() => setSelectedWf(w)}>
                      <strong>{w.name}</strong>
                      <span>{w.bundled ? "bundled" : "saved"}</span>
                      <em>{w.description}</em>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
            <div className="panel detail">
              <h2>{selectedWf?.name ?? "Select a workflow"}</h2>
              {selectedWf && (
                <>
                  <p>{selectedWf.description}</p>
                  <label>
                    target / var
                    <input value={wfTarget} onChange={(e) => setWfTarget(e.target.value)} />
                  </label>
                  <div className="actions">
                    <button disabled={busy} onClick={() => runWf(true)}>
                      Dry-run
                    </button>
                    <button disabled={busy} onClick={() => runWf(false)}>
                      Run
                    </button>
                  </div>
                  <div className="terminal">
                    <div className="term-title">Workflow // Output</div>
                    {termBody(log)}
                  </div>
                </>
              )}
            </div>
          </section>
        )}

        {tab === "settings" && (
          <section className="content single">
            <div className="panel detail">
              <h2>Settings</h2>
              {settings ? (
                <ul className="settings">
                  <li>
                    <strong>Data dir</strong> {settings.data_dir}
                  </li>
                  <li>
                    <strong>Config dir</strong> {settings.config_dir}
                  </li>
                  <li>
                    <strong>Signature enforce</strong>{" "}
                    {settings.require_signature ? "ON (env)" : "off — set CYBERSEC_REQUIRE_SIGNATURE=1"}
                  </li>
                  <li>
                    <strong>Docker</strong> {settings.has_docker ? "available" : "missing"}
                  </li>
                  <li>
                    <strong>Podman</strong> {settings.has_podman ? "available" : "missing"}
                  </li>
                </ul>
              ) : (
                <p>Loading…</p>
              )}
              <div className="terminal">
                <div className="term-title">Doctor // Report</div>
                {termBody(log)}
              </div>
            </div>
          </section>
        )}

        {(tab === "ai" || tab === "reports" || tab === "marketplace") && (
          <section className="content single">
            <div className="panel detail">
              <h2>{tab}</h2>
              <p>
                Stub — use the CLI for now (`cybersec {tab === "marketplace" ? "marketplace search" : tab}`).
                Library, Workflows, and Settings are wired to cybersec-core.
              </p>
            </div>
          </section>
        )}
      </main>
      {paletteOpen && (
        <div className="palette-backdrop" onClick={() => setPaletteOpen(false)}>
          <div className="palette" onClick={(e) => e.stopPropagation()}>
            <input
              autoFocus
              placeholder="type a command…"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
            <ul>
              {filtered.slice(0, 8).map((p) => (
                <li key={p.id}>
                  <button
                    onClick={() => {
                      setTab("library");
                      setSelected(p);
                      setPaletteOpen(false);
                    }}
                  >
                    Open {p.name}
                  </button>
                </li>
              ))}
            </ul>
          </div>
        </div>
      )}
    </div>
  );
}
