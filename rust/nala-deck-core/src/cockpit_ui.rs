// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! AAA Anti-AI-Slop Single-File Desktop Cockpit UI (0 CDNs, 4 Themes, 5 Languages, 6 Views).

use crate::NALA_DECK_VERSION;

pub fn render_cockpit_html(session_token: &str) -> String {
    let mut html = HTML_TEMPLATE.replace("__NALA_TOKEN__", session_token);
    html = html.replace("__NALA_VERSION__", NALA_DECK_VERSION);
    html
}

const HTML_TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="de" data-theme="gunmetal">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>NALA Deck v__NALA_VERSION__ · Tri-OS Pure Safe Rust Cockpit</title>
<style>
:root{
  --bg:#0d1015;--surface:#151a22;--card:#1b222c;--border:#293342;
  --text:#eef2f6;--muted:#8f9db2;--accent:#10c888;--accent2:#3b82f6;--warn:#f59e0b;--danger:#ef4444;
  --mono:ui-monospace,SFMono-Regular,Menlo,Monaco,Consolas,monospace;
  --sans:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,Roboto,Ubuntu,sans-serif;
}
[data-theme="emerald"]{
  --bg:#07130f;--surface:#0d1f19;--card:#122b23;--border:#1f493b;
  --text:#e8fff6;--muted:#88bcae;--accent:#10e89b;--accent2:#34d399;
}
[data-theme="porsche"]{
  --bg:#121316;--surface:#1a1c21;--card:#21242b;--border:#343944;
  --text:#f4f5f7;--muted:#9ba3b4;--accent:#b6f51f;--accent2:#d4ff33;
}
[data-theme="daylight"]{
  --bg:#f2f4f7;--surface:#ffffff;--card:#f8fafc;--border:#dce3ec;
  --text:#0f172a;--muted:#526075;--accent:#059669;--accent2:#2563eb;
}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--text);font-family:var(--sans);font-size:14px;line-height:1.45}
.shell{display:grid;grid-template-columns:250px 1fr;min-height:100vh}
.side{background:var(--surface);border-right:1px solid var(--border);padding:18px 14px;display:flex;flex-direction:column;gap:14px}
.brand{display:flex;align-items:center;gap:10px;padding:6px 8px}
.brand-mark{width:34px;height:34px;border-radius:9px;background:var(--accent);color:#04110b;display:grid;place-items:center;font-weight:800;font-family:var(--mono)}
.brand-title{font-weight:700;font-size:15px;letter-spacing:-0.01em}
.brand-sub{font-size:11px;color:var(--muted);font-family:var(--mono)}
.nav{display:flex;flex-direction:column;gap:4px}
.nav button{all:unset;cursor:pointer;padding:9px 11px;border-radius:8px;font-weight:500;color:var(--muted);display:flex;align-items:center;justify-content:space-between;transition:background .15s,color .15s}
.nav button:hover{background:rgba(127,127,127,.10);color:var(--text)}
.nav button.active{background:color-mix(in srgb,var(--accent) 16%,transparent);color:var(--accent);font-weight:600}
.main{padding:20px 24px;display:flex;flex-direction:column;gap:16px;overflow-x:hidden}
.topbar{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;background:var(--surface);border:1px solid var(--border);border-radius:12px;padding:10px 14px}
.controls{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
select,input,textarea{background:var(--card);color:var(--text);border:1px solid var(--border);border-radius:8px;padding:6px 10px;font-family:inherit;font-size:13px}
.btn{cursor:pointer;background:var(--card);color:var(--text);border:1px solid var(--border);border-radius:8px;padding:7px 12px;font-weight:600;font-size:12.5px}
.btn:hover{border-color:var(--accent)}
.btn-primary{background:var(--accent);color:#06130d;border-color:transparent}
.btn-danger{background:var(--danger);color:#fff;border-color:transparent}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px}
.card{background:var(--surface);border:1px solid var(--border);border-radius:12px;padding:14px}
.kpi-label{font-size:11.5px;color:var(--muted);text-transform:uppercase;letter-spacing:.04em}
.kpi-val{font-size:24px;font-weight:700;font-family:var(--mono);margin-top:4px}
.kpi-sub{font-size:12px;color:var(--muted);margin-top:2px}
.pill{display:inline-flex;align-items:center;gap:5px;padding:2px 8px;border-radius:999px;font-size:11px;font-family:var(--mono);background:color-mix(in srgb,var(--accent) 14%,transparent);color:var(--accent)}
.table{width:100%;border-collapse:collapse;font-size:12.5px}
.table th,.table td{padding:8px 10px;border-bottom:1px solid var(--border);text-align:left;vertical-align:top}
.table th{color:var(--muted);font-size:11px;text-transform:uppercase;letter-spacing:.04em}
.view{display:none;flex-direction:column;gap:14px}
.view.active{display:flex}
.modal-backdrop{position:fixed;inset:0;background:rgba(0,0,0,.62);display:none;align-items:center;justify-content:center;z-index:50;padding:16px}
.modal-backdrop.open{display:flex}
.modal{background:var(--surface);border:1px solid var(--border);border-radius:14px;max-width:480px;width:100%;padding:20px;box-shadow:0 20px 60px rgba(0,0,0,.45)}
.mono{font-family:var(--mono)}
.toast{position:fixed;right:18px;bottom:18px;background:var(--surface);border:1px solid var(--accent);padding:10px 14px;border-radius:10px;font-size:12.5px;display:none;z-index:60}
.toast.show{display:block}
@media(max-width:860px){.shell{grid-template-columns:1fr}.side{border-right:none;border-bottom:1px solid var(--border)}}
</style>
</head>
<body>
<div class="shell">
  <aside class="side">
    <div class="brand">
      <div class="brand-mark">ND</div>
      <div>
        <div class="brand-title">NALA Deck</div>
        <div class="brand-sub">v__NALA_VERSION__ · 0% Python</div>
      </div>
    </div>
    <nav class="nav" id="nav">
      <button class="active" data-view="sys"><span data-i18n="nav_sys">System &amp; Thermik</span><span class="pill">HAL</span></button>
      <button data-view="cmd"><span data-i18n="nav_cmd">Suche &amp; URL-Privacy</span><span class="pill">Ctrl+K</span></button>
      <button data-view="net"><span data-i18n="nav_net">Audio &amp; Ports</span><span class="pill">TCP</span></button>
      <button data-view="apps"><span data-i18n="nav_apps">Quick-Open &amp; KI</span><span class="pill">NALA</span></button>
      <button data-view="dream"><span data-i18n="nav_dream">Dream / REA / RSI</span><span class="pill">2-Click</span></button>
      <button data-view="mcp"><span data-i18n="nav_mcp">sHeriFF &amp; MCP</span><span class="pill">12 Tools</span></button>
    </nav>
    <div style="margin-top:auto;font-size:11.5px;color:var(--muted);padding:6px 8px;border-top:1px solid var(--border)">
      <div>Pure Safe Rust · #![forbid(unsafe_code)]</div>
      <div id="os-badge" class="mono">Loading HAL…</div>
    </div>
  </aside>

  <main class="main">
    <div class="topbar">
      <div style="display:flex;align-items:center;gap:10px">
        <span class="pill" id="live-pill">127.0.0.1 LOCAL-FIRST</span>
        <span style="font-size:12.5px;color:var(--muted)" data-i18n="subtitle">Tri-OS Desktop Cockpit (macOS · Ubuntu · Windows)</span>
      </div>
      <div class="controls">
        <select id="lang-sel" aria-label="Language">
          <option value="de">🇩🇪 DE</option>
          <option value="en">🇬🇧 EN</option>
          <option value="fr">🇫🇷 FR</option>
          <option value="it">🇮🇹 IT</option>
          <option value="rm">🇨🇭 RM</option>
        </select>
        <select id="theme-sel" aria-label="Theme">
          <option value="gunmetal">Gunmetal</option>
          <option value="emerald">NALA Emerald</option>
          <option value="porsche">Porsche v4</option>
          <option value="daylight">Daylight</option>
        </select>
        <button class="btn" id="refresh-btn" data-i18n="refresh">Aktualisieren</button>
      </div>
    </div>

    <section id="view-sys" class="view active">
      <div class="grid" id="kpi-grid"></div>
      <div class="card">
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px">
          <div>
            <strong>🐾 Nala Quiet / Eco-Thermal Schutzschild</strong>
            <div style="font-size:12.5px;color:var(--muted)">Sanfte 4-Punkt-Kurve (45°C → 0% · 60°C → 25% · 72°C → 55% · 82°C → 90%) fuer Mensch &amp; Katze Nala.</div>
          </div>
          <button class="btn btn-primary" onclick="openConfirm('DECK-RSI-04')">🚀 1. Klick: Quiet-Preset aktivieren</button>
        </div>
      </div>
    </section>

    <section id="view-cmd" class="view">
      <div class="card">
        <strong data-i18n="fuzzy_title">Rust Zero-Alloc Fuzzy Suche (Quick-Open &amp; Befehle)</strong>
        <div style="display:flex;gap:8px;margin-top:10px">
          <input id="fuzzy-input" placeholder="App oder Befehl filtern…" style="flex:1">
        </div>
        <div id="fuzzy-results" style="margin-top:10px;display:grid;gap:6px"></div>
      </div>
      <div class="card">
        <strong>sHeriFF O(N) URL Tracking-Sanitizer</strong>
        <div style="display:flex;gap:8px;margin-top:10px">
          <input id="url-input" value="https://example.org/watch?v=nala&utm_source=x&fbclid=123&si=track" style="flex:1">
          <button class="btn btn-primary" onclick="cleanUrl()">Clean URL</button>
        </div>
        <div id="url-out" class="mono" style="margin-top:10px;font-size:12.5px;color:var(--accent)"></div>
      </div>
    </section>

    <section id="view-net" class="view">
      <div class="card" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px">
        <div>
          <strong>🎙️ Audio &amp; Mic Mute HAL</strong>
          <div id="audio-status" class="mono" style="font-size:12px;color:var(--muted)">Lade Audio-Status…</div>
        </div>
        <button class="btn btn-primary" onclick="toggleMic()">Mic Mute umschalten</button>
      </div>
      <div class="card">
        <strong>Offene TCP Listening Ports</strong>
        <table class="table" style="margin-top:8px">
          <thead><tr><th>Proto</th><th>Adresse</th><th>Port</th><th>Prozess</th></tr></thead>
          <tbody id="ports-body"></tbody>
        </table>
      </div>
    </section>

    <section id="view-apps" class="view">
      <div class="card">
        <strong>Installierte NALA Apps</strong>
        <div id="apps-list" class="grid" style="margin-top:10px"></div>
      </div>
      <div class="card">
        <strong>Lokale WebGUIs &amp; AI Endpoints (launchers.toml)</strong>
        <div id="launchers-list" style="margin-top:10px;display:grid;gap:8px"></div>
      </div>
    </section>

    <section id="view-dream" class="view">
      <div class="card" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px">
        <div>
          <strong>🌙 Dream / REA / RSI Loesungs- &amp; Delta-Matrix</strong>
          <div id="council-probe" class="mono" style="font-size:12px;color:var(--muted)">Pruefe lokalen NALA Compute Endpoint…</div>
        </div>
        <div style="display:flex;gap:8px;align-items:center">
          <select id="ide-sel">
            <option value="Antigravity">Antigravity</option>
            <option value="OpenAI Codex">OpenAI Codex</option>
            <option value="ZCode">ZCode</option>
            <option value="OpenCode">OpenCode</option>
          </select>
          <button class="btn" onclick="probeCouncil()">Lokalen NALA-Check starten</button>
        </div>
      </div>
      <div id="proposals-list" style="display:grid;gap:10px"></div>
      <div class="card">
        <strong>Generierter Multi-IDE Prompt (inkl. Pflicht-Schlussblock)</strong>
        <textarea id="prompt-preview" rows="7" style="width:100%;margin-top:8px;font-family:var(--mono);font-size:12px"></textarea>
        <div style="margin-top:8px;display:flex;justify-content:flex-end">
          <button class="btn btn-primary" onclick="copyPrompt()">Prompt kopieren</button>
        </div>
      </div>
    </section>

    <section id="view-mcp" class="view">
      <div class="card">
        <strong>🛡️ sHeriFF 5-Layer Security &amp; Zero-PII</strong>
        <ul style="margin:8px 0 0 18px;color:var(--muted)">
          <li>SEC-01: SSRF Metadata Block (169.254.169.254 / file:// blockiert)</li>
          <li>SEC-02: HTML/SVG Breakout Escaping aktiv</li>
          <li>SEC-03: Path-Traversal &amp; Shell-Injection Blockade (Argument-Arrays)</li>
          <li>SEC-04: 256 KiB Body Cap (HTTP 413) + X-NALA-Token Session-Schutz</li>
          <li>SEC-05: Strict NoSniff, SAMEORIGIN, No-Referrer Headers</li>
        </ul>
      </div>
      <div class="card">
        <strong>🔌 12-Tool Stdio MCP Config (nala-deck --stdio-mcp)</strong>
        <pre id="mcp-json" class="mono" style="background:var(--card);padding:10px;border-radius:8px;overflow:auto;font-size:12px"></pre>
        <button class="btn btn-primary" onclick="copyMcp()">MCP Config kopieren</button>
      </div>
    </section>
  </main>
</div>

<div class="modal-backdrop" id="confirm-modal">
  <div class="modal">
    <h3 style="margin:0 0 8px 0">Wollen Sie wirklich?</h3>
    <p id="confirm-title" style="margin:0 0 6px 0;font-weight:600"></p>
    <p style="margin:0 0 16px 0;font-size:12.5px;color:var(--muted)">
      Vor der Ausfuehrung legt NALA Deck automatisch einen atomaren NCSP v2.5 Snapshot im lokalen Config-Ordner an.
    </p>
    <div style="display:flex;justify-content:space-between;gap:10px">
      <button class="btn" onclick="closeConfirm()">Abbrechen</button>
      <button class="btn btn-primary" onclick="executeConfirmed()">✅ AUSFÜHREN</button>
    </div>
  </div>
</div>
<div class="toast" id="toast"></div>

<script>
const TOKEN = "__NALA_TOKEN__";
const I18N = {
  de:{nav_sys:"System & Thermik",nav_cmd:"Suche & URL-Privacy",nav_net:"Audio & Ports",nav_apps:"Quick-Open & KI",nav_dream:"Dream / REA / RSI",nav_mcp:"sHeriFF & MCP",refresh:"Aktualisieren",subtitle:"Tri-OS Desktop Cockpit (macOS · Ubuntu · Windows)",fuzzy_title:"Rust Zero-Alloc Fuzzy Suche"},
  en:{nav_sys:"System & Thermals",nav_cmd:"Search & URL Privacy",nav_net:"Audio & Ports",nav_apps:"Quick-Open & AI",nav_dream:"Dream / REA / RSI",nav_mcp:"sHeriFF & MCP",refresh:"Refresh",subtitle:"Tri-OS Desktop Cockpit (macOS · Ubuntu · Windows)",fuzzy_title:"Rust Zero-Alloc Fuzzy Search"},
  fr:{nav_sys:"Système & Thermique",nav_cmd:"Recherche & Confidentialité",nav_net:"Audio & Ports",nav_apps:"Quick-Open & IA",nav_dream:"Dream / REA / RSI",nav_mcp:"sHeriFF & MCP",refresh:"Actualiser",subtitle:"Cockpit Bureau Tri-OS (macOS · Ubuntu · Windows)",fuzzy_title:"Recherche Floue Rust Zero-Alloc"},
  it:{nav_sys:"Sistema & Termica",nav_cmd:"Ricerca & Privacy URL",nav_net:"Audio & Porte",nav_apps:"Quick-Open & IA",nav_dream:"Dream / REA / RSI",nav_mcp:"sHeriFF & MCP",refresh:"Aggiorna",subtitle:"Cockpit Desktop Tri-OS (macOS · Ubuntu · Windows)",fuzzy_title:"Ricerca Fuzzy Rust Zero-Alloc"},
  rm:{nav_sys:"Sistem & Termica",nav_cmd:"Tschertga & Privacy URL",nav_net:"Audio & Ports",nav_apps:"Quick-Open & IA",nav_dream:"Dream / REA / RSI",nav_mcp:"sHeriFF & MCP",refresh:"Actualisar",subtitle:"Cockpit Tri-OS (macOS · Ubuntu · Windows)",fuzzy_title:"Tschertga Fuzzy Rust Zero-Alloc"}
};
let state = { apps: [], proposals: [], pendingId: null };

function toast(msg){
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.add("show");
  setTimeout(()=>el.classList.remove("show"), 3200);
}
async function api(path, method="GET", body=null){
  const headers = {"X-NALA-Token": TOKEN};
  if(body !== null) headers["Content-Type"] = "application/json";
  const res = await fetch(path, {method, headers, body: body ? JSON.stringify(body) : null});
  return await res.json();
}
function esc(s){
  return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");
}

document.querySelectorAll("#nav button").forEach(btn=>{
  btn.addEventListener("click",()=>{
    document.querySelectorAll("#nav button").forEach(b=>b.classList.remove("active"));
    document.querySelectorAll(".view").forEach(v=>v.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById("view-"+btn.dataset.view).classList.add("active");
  });
});
document.getElementById("theme-sel").addEventListener("change", e=>{
  document.documentElement.setAttribute("data-theme", e.target.value);
});
document.getElementById("lang-sel").addEventListener("change", e=>{
  const dict = I18N[e.target.value] || I18N.de;
  document.querySelectorAll("[data-i18n]").forEach(el=>{
    const k = el.getAttribute("data-i18n");
    if(dict[k]) el.textContent = dict[k];
  });
});
document.getElementById("refresh-btn").addEventListener("click", refreshAll);
document.getElementById("fuzzy-input").addEventListener("input", renderFuzzy);
document.addEventListener("keydown", e=>{
  if((e.ctrlKey || e.metaKey) && e.key.toLowerCase()==="k"){
    e.preventDefault();
    document.querySelector('[data-view="cmd"]').click();
    document.getElementById("fuzzy-input").focus();
  }
});

async function refreshAll(){
  const [tel, caps, ports, audio, appsData, props] = await Promise.all([
    api("/api/telemetry"), api("/api/capabilities"), api("/api/ports"),
    api("/api/audio"), api("/api/apps"), api("/api/dream/proposals")
  ]);
  document.getElementById("os-badge").textContent = tel.os_name + " (" + tel.arch + ")";
  const kpis = [
    ["CPU Load", tel.cpu_load_pct.toFixed(1) + "%", tel.cpu_cores + " Cores · " + tel.hostname],
    ["RAM", tel.ram_used_mb + " MB", "Total: " + tel.ram_total_mb + " MB · Swap: " + tel.swap_used_mb + " MB"],
    ["Thermik & Fan", tel.temp_celsius !== null ? tel.temp_celsius + " °C" : "N/A", "Fan: " + (tel.fan_rpm !== null ? tel.fan_rpm + " RPM" : "Auto")],
    ["Akku & Uptime", tel.battery_pct !== null ? tel.battery_pct + "%" : "AC / Desktop", Math.floor(tel.uptime_secs/60) + " min Uptime"]
  ];
  document.getElementById("kpi-grid").innerHTML = kpis.map(k=>
    `<div class="card"><div class="kpi-label">${esc(k[0])}</div><div class="kpi-val">${esc(k[1])}</div><div class="kpi-sub">${esc(k[2])}</div></div>`
  ).join("");

  document.getElementById("audio-status").textContent = audio.backend + " · Mic Muted: " + audio.mic_muted + " (" + audio.detail + ")";
  document.getElementById("ports-body").innerHTML = ports.slice(0, 40).map(p=>
    `<tr><td class="mono">${esc(p.protocol)}</td><td class="mono">${esc(p.local_addr)}</td><td class="mono">${p.port}</td><td>${esc(p.process)}</td></tr>`
  ).join("") || "<tr><td colspan='4'>Keine offenen Ports gefunden</td></tr>";

  state.apps = appsData.apps || [];
  document.getElementById("apps-list").innerHTML = (state.apps.length ? state.apps.map(a=>
    `<div class="card" style="display:flex;justify-content:space-between;align-items:center;gap:8px">
      <div><strong>${esc(a.name)}</strong><div class="mono" style="font-size:11px;color:var(--muted)">${esc(a.path)}</div></div>
      <button class="btn" onclick='openTarget(${JSON.stringify(a.path)})'>Start</button>
    </div>`).join("") : "<div style='color:var(--muted)'>Keine weiteren NALA Apps lokal erkannt — eigene Bookmarks unten hinzufuegen.</div>");

  const launchers = appsData.launchers || [];
  document.getElementById("launchers-list").innerHTML = launchers.map(l=>
    `<div style="display:flex;justify-content:space-between;align-items:center;padding:8px;background:var(--card);border-radius:8px;border:1px solid var(--border)">
      <div><strong>${esc(l.name)}</strong> <span class="pill">${esc(l.category)}</span><div class="mono" style="font-size:11.5px;color:var(--muted)">${esc(l.url)}</div></div>
      <button class="btn btn-primary" onclick='openTarget(${JSON.stringify(l.url)})'>Oeffnen</button>
    </div>`
  ).join("");

  state.proposals = props;
  document.getElementById("proposals-list").innerHTML = props.map(p=>
    `<div class="card">
      <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
        <div><span class="pill">${esc(p.id)}</span> <strong>${esc(p.title)}</strong></div>
        <span class="mono" style="font-size:11.5px;color:var(--muted)">NCSP ${esc(p.risk)} · ${esc(p.status)}</span>
      </div>
      <p style="margin:6px 0;color:var(--muted);font-size:12.5px">${esc(p.summary)}</p>
      <div style="font-size:12px;display:grid;gap:2px;margin-bottom:8px">
        <div>⚡ Δ Performance: ${esc(p.delta_perf)}</div>
        <div>✨ Δ Features: ${esc(p.delta_features)}</div>
        <div>🛡️ Δ Sicherheit: ${esc(p.delta_security)}</div>
      </div>
      <div style="display:flex;gap:8px;flex-wrap:wrap">
        <button class="btn btn-primary" onclick='openConfirm(${JSON.stringify(p.id)})'>🚀 1. Klick: Installieren / Umsetzen</button>
        <button class="btn" onclick='compilePrompt(${JSON.stringify(p.id)})'>📋 Prompt generieren</button>
      </div>
    </div>`
  ).join("");

  document.getElementById("mcp-json").textContent = JSON.stringify({
    mcpServers: {"nala-deck": {command: "nala-deck", args: ["--stdio-mcp"]}}
  }, null, 2);
  renderFuzzy();
}

function renderFuzzy(){
  const q = document.getElementById("fuzzy-input").value.toLowerCase().trim();
  const items = state.apps.map(a=>({name:a.name,target:a.path}))
    .concat(["System & Thermik","Clean URL","Mic Mute","Dream / RSI"].map(n=>({name:n,target:""})));
  const hits = items.filter(i=>!q || i.name.toLowerCase().includes(q)).slice(0,12);
  document.getElementById("fuzzy-results").innerHTML = hits.map(h=>
    `<div style="display:flex;justify-content:space-between;padding:6px 10px;background:var(--card);border-radius:8px;border:1px solid var(--border)">
      <span>${esc(h.name)}</span>
      ${h.target ? `<button class="btn" onclick='openTarget(${JSON.stringify(h.target)})'>Open</button>` : `<span class="pill">Action</span>`}
    </div>`
  ).join("");
}

async function cleanUrl(){
  const raw = document.getElementById("url-input").value;
  const r = await api("/api/clean-url", "POST", {url: raw});
  document.getElementById("url-out").textContent = r.cleaned || "";
}
async function toggleMic(){
  const r = await api("/api/audio/mic-toggle", "POST", {});
  document.getElementById("audio-status").textContent = r.backend + " · Mic Muted: " + r.mic_muted;
  toast("Audio HAL aktualisiert");
}
async function openTarget(t){
  const r = await api("/api/open", "POST", {target: t});
  toast(r.ok ? "Geoeffnet: " + t : "Fehler: " + r.error);
}
function openConfirm(id){
  state.pendingId = id;
  const p = state.proposals.find(x=>x.id===id) || {id, title:"Optimierung"};
  document.getElementById("confirm-title").textContent = p.id + " — " + p.title;
  document.getElementById("confirm-modal").classList.add("open");
}
function closeConfirm(){
  state.pendingId = null;
  document.getElementById("confirm-modal").classList.remove("open");
}
async function executeConfirmed(){
  const id = state.pendingId;
  closeConfirm();
  if(!id) return;
  const r = await api("/api/dream/apply", "POST", {proposal_id: id});
  toast(r.ok ? "✓ NCSP Snapshot gespeichert & " + id + " ausgefuehrt" : "Fehler: " + (r.error || "failed"));
}
async function compilePrompt(id){
  const tool = document.getElementById("ide-sel").value;
  const r = await api("/api/dream/compile-prompt", "POST", {tool, proposal_id: id});
  document.getElementById("prompt-preview").value = r.prompt || "";
  toast("Prompt fuer " + tool + " erstellt");
}
async function probeCouncil(){
  const r = await api("/api/dream/council-probe");
  document.getElementById("council-probe").textContent =
    (r.online ? "🟢 Verbunden: " : "🟡 Offline-Fallback: ") + r.endpoint + " (" + r.mode + ")";
}
function copyPrompt(){
  navigator.clipboard.writeText(document.getElementById("prompt-preview").value);
  toast("Prompt in Zwischenablage kopiert");
}
function copyMcp(){
  navigator.clipboard.writeText(document.getElementById("mcp-json").textContent);
  toast("MCP JSON kopiert");
}

refreshAll();
probeCouncil();
</script>
</body>
</html>
"##;
