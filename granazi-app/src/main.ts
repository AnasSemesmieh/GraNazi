import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// --- Tab Navigation ---
document.querySelectorAll("[data-tab]").forEach((link) => {
  link.addEventListener("click", (e) => {
    e.preventDefault();
    const tab = (link as HTMLElement).dataset.tab!;
    
    document.querySelectorAll(".nav-links a").forEach((l) => l.classList.remove("active"));
    link.classList.add("active");
    
    document.querySelectorAll(".tab-content").forEach((t) => t.classList.remove("active"));
    document.getElementById(`tab-${tab}`)?.classList.add("active");

    if (tab === "dashboard") loadAnalytics();
    if (tab === "history") loadHistory();
    if (tab === "settings") loadSettings();
  });
});

// --- Health Check ---
async function checkHealth() {
  try {
    const online = await invoke<boolean>("get_health");
    console.log("Health check result:", online);
    const badge = document.getElementById("status-badge")!;
    badge.textContent = online ? "online" : "offline";
    badge.className = `status-badge ${online ? "online" : "offline"}`;
  } catch (e) {
    console.error("Health check error:", e);
    const badge = document.getElementById("status-badge")!;
    badge.textContent = "offline";
    badge.className = "status-badge offline";
  }
}

// --- Analytics ---
async function loadAnalytics() {
  try {
    const data = await invoke<{
      total_corrections: number;
      accepted_corrections: number;
      grammar_count: number;
      clarity_count: number;
      tone_count: number;
    }>("get_analytics");

    document.getElementById("stat-total")!.textContent = String(data.total_corrections);
    document.getElementById("stat-accepted")!.textContent = String(data.accepted_corrections);
    const rate = data.total_corrections > 0
      ? Math.round((data.accepted_corrections / data.total_corrections) * 100)
      : 0;
    document.getElementById("stat-rate")!.textContent = `${rate}%`;

    const total = data.grammar_count + data.clarity_count + data.tone_count || 1;
    (document.getElementById("bar-grammar") as HTMLElement).style.width = `${(data.grammar_count / total) * 100}%`;
    (document.getElementById("bar-clarity") as HTMLElement).style.width = `${(data.clarity_count / total) * 100}%`;
    (document.getElementById("bar-tone") as HTMLElement).style.width = `${(data.tone_count / total) * 100}%`;
    document.getElementById("count-grammar")!.textContent = String(data.grammar_count);
    document.getElementById("count-clarity")!.textContent = String(data.clarity_count);
    document.getElementById("count-tone")!.textContent = String(data.tone_count);
  } catch (e) {
    console.error("Failed to load analytics:", e);
  }
}

// --- History ---
async function loadHistory() {
  try {
    const records = await invoke<Array<{
      id: number;
      timestamp: string;
      app_name: string;
      original_text: string;
      suggestion: string;
      explanation: string | null;
      category: string;
      accepted: boolean;
    }>>("get_history", { limit: 100 });

    const list = document.getElementById("history-list")!;
    if (records.length === 0) {
      list.innerHTML = '<p class="empty-state">No corrections yet. Start typing in any app!</p>';
      return;
    }

    list.innerHTML = records.map((r) => `
      <div class="history-item ${r.accepted ? 'accepted' : 'dismissed'}">
        <div class="history-meta">
          <span class="history-app">${escapeHtml(r.app_name)}</span>
          <span class="history-time">${new Date(r.timestamp).toLocaleString()}</span>
          <span class="history-category cat-${r.category}">${r.category}</span>
        </div>
        <div class="history-content">
          <span class="original">${escapeHtml(r.original_text)}</span>
          <span class="arrow">\u2192</span>
          <span class="suggestion">${escapeHtml(r.suggestion)}</span>
        </div>
        ${r.explanation ? `<div class="history-explanation">${escapeHtml(r.explanation)}</div>` : ''}
      </div>
    `).join("");
  } catch (e) {
    console.error("Failed to load history:", e);
  }
}

// --- Settings ---
async function loadSettings() {
  try {
    const config = await invoke<{
      ollama_endpoint: string;
      model_name: string;
      tone: string;
      idle_timeout_ms: number;
      clipboard_fallback: boolean;
      ignored_apps: string[];
    }>("get_config");

    (document.getElementById("ollama-endpoint") as HTMLInputElement).value = config.ollama_endpoint;
    (document.getElementById("tone-pref") as HTMLSelectElement).value = config.tone;
    (document.getElementById("idle-timeout") as HTMLInputElement).value = String(config.idle_timeout_ms / 1000);
    document.getElementById("idle-timeout-value")!.textContent = `${config.idle_timeout_ms / 1000}s`;
    (document.getElementById("clipboard-fallback") as HTMLInputElement).checked = config.clipboard_fallback;
    (document.getElementById("ignored-apps") as HTMLInputElement).value = config.ignored_apps.join(", ");

    await refreshModels(config.model_name);
  } catch (e) {
    console.error("Failed to load settings:", e);
  }
}

async function refreshModels(currentModel?: string) {
  try {
    const models = await invoke<string[]>("list_models");
    const select = document.getElementById("model-name") as HTMLSelectElement;
    select.innerHTML = models.map((m) =>
      `<option value="${escapeHtml(m)}" ${m === currentModel ? 'selected' : ''}>${escapeHtml(m)}</option>`
    ).join("");
  } catch {
    // Ollama probably offline
  }
}

document.getElementById("refresh-models")?.addEventListener("click", () => refreshModels());

document.getElementById("idle-timeout")?.addEventListener("input", (e) => {
  const val = (e.target as HTMLInputElement).value;
  document.getElementById("idle-timeout-value")!.textContent = `${val}s`;
});

document.getElementById("settings-form")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  const config = {
    ollama_endpoint: (document.getElementById("ollama-endpoint") as HTMLInputElement).value,
    model_name: (document.getElementById("model-name") as HTMLSelectElement).value,
    tone: (document.getElementById("tone-pref") as HTMLSelectElement).value,
    idle_timeout_ms: parseFloat((document.getElementById("idle-timeout") as HTMLInputElement).value) * 1000,
    poll_interval_ms: 500,
    max_chars: 10000,
    clipboard_fallback: (document.getElementById("clipboard-fallback") as HTMLInputElement).checked,
    ignored_apps: (document.getElementById("ignored-apps") as HTMLInputElement).value
      .split(",").map((s: string) => s.trim()).filter((s: string) => s.length > 0),
    enabled: true,
  };

  try {
    await invoke("save_config", { config });
    alert("Settings saved!");
  } catch (e) {
    alert(`Failed to save: ${e}`);
  }
});

// --- Utility ---
function escapeHtml(str: string): string {
  const div = document.createElement("div");
  div.textContent = str;
  return div.innerHTML;
}

// --- Init ---
// Wait for Tauri to be ready before invoking commands
document.addEventListener("DOMContentLoaded", () => {
  setTimeout(() => {
    checkHealth();
    loadAnalytics();
    setInterval(checkHealth, 30000);
  }, 100);
});

// --- Try It: Manual Text Check ---
document.getElementById("try-it-btn")?.addEventListener("click", async () => {
  const input = document.getElementById("try-it-input") as HTMLTextAreaElement;
  const resultsDiv = document.getElementById("try-it-results")!;
  const btn = document.getElementById("try-it-btn") as HTMLButtonElement;
  const text = input.value.trim();

  if (!text) {
    resultsDiv.innerHTML = '<p class="try-it-empty">Please enter some text to check.</p>';
    return;
  }

  btn.disabled = true;
  btn.textContent = "Checking...";
  resultsDiv.innerHTML = '<p class="try-it-loading">Sending to Ollama...</p>';

  try {
    const corrections = await invoke<Array<{
      offset: number;
      length: number;
      original: string;
      suggestion: string;
      explanation: string;
      category: string;
    }>>("check_text", { text });

    if (corrections.length === 0) {
      resultsDiv.innerHTML = '<p class="try-it-perfect">No issues found! Your text looks good.</p>';
    } else {
      resultsDiv.innerHTML = `
        <p class="try-it-count">Found ${corrections.length} suggestion${corrections.length > 1 ? 's' : ''}:</p>
        ${corrections.map((c) => `
          <div class="correction-card">
            <div class="correction-header">
              <span class="correction-category cat-${c.category}">${c.category}</span>
            </div>
            <div class="correction-body">
              <span class="correction-original">${escapeHtml(c.original)}</span>
              <span class="correction-arrow">\u2192</span>
              <span class="correction-suggestion">${escapeHtml(c.suggestion)}</span>
            </div>
            <div class="correction-explanation">${escapeHtml(c.explanation)}</div>
          </div>
        `).join("")}
      `;
    }
  } catch (e) {
    resultsDiv.innerHTML = `<p class="try-it-error">Error: ${escapeHtml(String(e))}</p>`;
  } finally {
    btn.disabled = false;
    btn.textContent = "Check Text";
  }
});

// --- Global Hotkey Capture Events ---
listen<string>("capture-started", (event) => {
  // Switch to dashboard tab and show loading state
  document.querySelectorAll(".nav-links a").forEach((l) => l.classList.remove("active"));
  document.querySelector('[data-tab="dashboard"]')?.classList.add("active");
  document.querySelectorAll(".tab-content").forEach((t) => t.classList.remove("active"));
  document.getElementById("tab-dashboard")?.classList.add("active");

  const resultsDiv = document.getElementById("try-it-results")!;
  const input = document.getElementById("try-it-input") as HTMLTextAreaElement;
  input.value = event.payload;
  resultsDiv.innerHTML = '<p class="try-it-loading">Checking captured text with Ollama...</p>';
});

listen<Array<{
  id: number;
  offset: number;
  length: number;
  original: string;
  suggestion: string;
  explanation: string;
  category: string;
}>>("capture-results", (event) => {
  const corrections = event.payload;
  const resultsDiv = document.getElementById("try-it-results")!;

  if (corrections.length === 0) {
    resultsDiv.innerHTML = '<p class="try-it-perfect">No issues found! Your text looks good.</p>';
  } else {
    resultsDiv.innerHTML = `
      <p class="try-it-count">Found ${corrections.length} suggestion${corrections.length > 1 ? 's' : ''} (captured via Ctrl+Shift+G):</p>
      ${corrections.map((c) => `
        <div class="correction-card" id="correction-${c.id}">
          <div class="correction-header">
            <span class="correction-category cat-${c.category}">${c.category}</span>
          </div>
          <div class="correction-body">
            <span class="correction-original">${escapeHtml(c.original)}</span>
            <span class="correction-arrow">\u2192</span>
            <span class="correction-suggestion">${escapeHtml(c.suggestion)}</span>
          </div>
          <div class="correction-explanation">${escapeHtml(c.explanation)}</div>
          <div class="correction-actions">
            <button class="btn-apply" data-id="${c.id}" data-suggestion="${escapeHtml(c.suggestion)}">Apply</button>
            <button class="btn-dismiss" data-id="${c.id}">Dismiss</button>
          </div>
        </div>
      `).join("")}
    `;

    // Attach event listeners for Apply/Dismiss
    resultsDiv.querySelectorAll(".btn-apply").forEach((btn) => {
      btn.addEventListener("click", async (e) => {
        const el = e.target as HTMLElement;
        const id = parseInt(el.dataset.id!);
        const suggestion = el.dataset.suggestion!;
        try {
          await invoke("apply_correction", { id, suggestion });
          const card = document.getElementById(`correction-${id}`);
          if (card) card.classList.add("applied");
          el.textContent = "Applied!";
          el.setAttribute("disabled", "true");
        } catch (err) {
          alert(`Failed to apply: ${err}`);
        }
      });
    });

    resultsDiv.querySelectorAll(".btn-dismiss").forEach((btn) => {
      btn.addEventListener("click", (e) => {
        const el = e.target as HTMLElement;
        const id = el.dataset.id!;
        const card = document.getElementById(`correction-${id}`);
        if (card) card.classList.add("dismissed");
      });
    });
  }
});

listen<string>("capture-error", (event) => {
  const resultsDiv = document.getElementById("try-it-results")!;
  resultsDiv.innerHTML = `<p class="try-it-error">${escapeHtml(event.payload)}</p>`;

  // Show window so user sees the error
  if (document.getElementById("tab-dashboard")?.classList.contains("active")) {
    // already visible
  }
});
