import { useEffect, useMemo, useState } from "react";

type Plugin = {
  id: string;
  name: string;
  category: string;
  description: string;
  version?: string;
};

const MOCK: Plugin[] = [
  { id: "nmap", name: "Nmap", category: "network", description: "Network scanner" },
  { id: "nuclei", name: "Nuclei", category: "web", description: "Template vulnerability scanner" },
  { id: "cybersec-recon", name: "Recon", category: "custom", description: "Built-in reconnaissance" },
];

async function invokeList(): Promise<Plugin[]> {
  try {
    // Tauri IPC when available
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<Plugin[]>("list_plugins");
  } catch {
    return MOCK;
  }
}

export default function App() {
  const [plugins, setPlugins] = useState<Plugin[]>([]);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<Plugin | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [theme, setTheme] = useState<"dark" | "light">("dark");

  useEffect(() => {
    invokeList().then(setPlugins);
  }, []);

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

  const filtered = useMemo(() => {
    const q = query.toLowerCase();
    return plugins.filter(
      (p) =>
        p.id.includes(q) ||
        p.name.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q) ||
        p.category.includes(q)
    );
  }, [plugins, query]);

  return (
    <div className={`shell theme-${theme}`}>
      <aside className="sidebar">
        <div className="brand">CyberSec OS</div>
        <nav>
          <button className="nav active">Library</button>
          <button className="nav">Workflows</button>
          <button className="nav">AI</button>
          <button className="nav">Reports</button>
          <button className="nav">Marketplace</button>
          <button className="nav">Settings</button>
        </nav>
        <button className="theme-toggle" onClick={() => setTheme(theme === "dark" ? "light" : "dark")}>
          {theme === "dark" ? "Light mode" : "Dark mode"}
        </button>
      </aside>
      <main className="main">
        <header className="topbar">
          <input
            className="search"
            placeholder="Search tools (Ctrl+K)"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          <button onClick={() => setPaletteOpen(true)}>Command palette</button>
        </header>
        <section className="content">
          <div className="panel list">
            <h2>Tool library</h2>
            <ul>
              {filtered.map((p) => (
                <li key={p.id}>
                  <button onClick={() => setSelected(p)}>
                    <strong>{p.name}</strong>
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
                <div className="actions">
                  <button>Install</button>
                  <button>Launch</button>
                  <button>Verify</button>
                </div>
                <div className="terminal">
                  <div className="term-title">Integrated terminal</div>
                  <pre>{`$ cybersec install --tool ${selected.id}\n$ cybersec launch ${selected.id}`}</pre>
                </div>
              </>
            )}
          </div>
        </section>
      </main>
      {paletteOpen && (
        <div className="palette-backdrop" onClick={() => setPaletteOpen(false)}>
          <div className="palette" onClick={(e) => e.stopPropagation()}>
            <input autoFocus placeholder="Type a command…" value={query} onChange={(e) => setQuery(e.target.value)} />
            <ul>
              {filtered.slice(0, 8).map((p) => (
                <li key={p.id}>
                  <button
                    onClick={() => {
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
