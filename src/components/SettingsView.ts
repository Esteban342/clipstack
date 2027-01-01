import type { AppLang, AppSettings } from "../types/settings";

export type SettingsTab = "general" | "appearance" | "hotkeys" | "privacy";

const PRESET_COLORS = [
  { name: "Bermellón", hex: "#ff5a36" },
  { name: "Azul Cobalto", hex: "#3b82f6" },
  { name: "Esmeralda", hex: "#10b981" },
  { name: "Ámbar", hex: "#f59e0b" },
  { name: "Violeta", hex: "#8b5cf6" },
  { name: "Rosa", hex: "#ec4899" },
  { name: "Cian", hex: "#06b6d4" },
  { name: "Lima", hex: "#84cc16" },
];

export interface SettingsViewActions {
  onClose: () => void;
  onSaveSettings: (next: AppSettings) => Promise<void>;
  onToggleAutostart: (enabled: boolean) => Promise<void>;
  onClearEverything: () => Promise<void>;
}

export class SettingsView {
  private activeTab: SettingsTab = "general";
  private recordingKey: keyof AppSettings["hotkeys"] | null = null;
  private confirmClear = false;
  private settings: AppSettings | null = null;
  private autostartEnabled = false;

  constructor(
    private readonly rootEl: HTMLElement,
    private readonly bodyEl: HTMLElement,
    private readonly backBtn: HTMLButtonElement,
    private readonly tabBtns: NodeListOf<HTMLButtonElement>,
    private readonly actions: SettingsViewActions
  ) {
    this.backBtn.addEventListener("click", () => this.close());
    this.tabBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        this.recordingKey = null;
        this.tabBtns.forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        this.activeTab = (btn.dataset.tab as SettingsTab) ?? "general";
        this.render();
      });
    });
  }

  isOpen(): boolean {
    return !this.rootEl.hidden;
  }

  isRecording(): boolean {
    return this.recordingKey !== null;
  }

  open(settings: AppSettings, autostart: boolean): void {
    this.settings = structuredClone(settings);
    this.autostartEnabled = autostart;
    this.recordingKey = null;
    this.confirmClear = false;
    this.rootEl.hidden = false;
    this.render();
  }

  close(): void {
    this.recordingKey = null;
    this.confirmClear = false;
    this.rootEl.hidden = true;
    this.actions.onClose();
  }

  handleKeyDown(e: KeyboardEvent): boolean {
    if (!this.recordingKey || !this.settings) return false;
    e.preventDefault();
    e.stopPropagation();

    if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return true;
    if (!e.ctrlKey && !e.altKey && !e.shiftKey) return true;

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey) parts.push("Shift");
    parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);

    const combo = parts.join(" + ");
    if (["Ctrl + C", "Ctrl + V", "Alt + F4"].includes(combo)) return true;

    this.settings.hotkeys[this.recordingKey] = combo;
    this.recordingKey = null;
    void this.actions.onSaveSettings(this.settings);
    this.render();
    return true;
  }

  private render(): void {
    if (!this.settings) return;
    const s = this.settings;
    const es = s.lang === "es";
    this.bodyEl.innerHTML = "";
    this.confirmClear = false;

    if (this.activeTab === "general") {
      this.bodyEl.innerHTML = `
        <div class="setting-row">
          <div class="setting-info">
            <span class="setting-title">${es ? "Iniciar con Windows" : "Launch at startup"}</span>
            <span class="setting-desc">${es ? "Abre ClipStack oculto en el reloj al prender tu PC." : "Start ClipStack in the system tray on boot."}</span>
          </div>
          <div id="sw-autostart" class="switch ${this.autostartEnabled ? "on" : ""}"><div class="switch-knob"></div></div>
        </div>
        <div class="setting-row">
          <div class="setting-info">
            <span class="setting-title">${es ? "Idioma de la interfaz" : "Interface language"}</span>
            <span class="setting-desc">${es ? "Cambia los textos de ventanas y menús." : "Change labels across windows and menus."}</span>
          </div>
          <select id="sel-lang" class="lang-select">
            <option value="es" ${s.lang === "es" ? "selected" : ""}>Español</option>
            <option value="en" ${s.lang === "en" ? "selected" : ""}>English</option>
          </select>
        </div>
        <div class="setting-row">
          <div class="setting-info">
            <span class="setting-title">${es ? "Reemplazo automático (Ctrl + Z)" : "Live swap undo (Ctrl + Z)"}</span>
            <span class="setting-desc">${es ? "Al usar el atajo de rotación, deshace lo último pegado antes de poner el siguiente." : "Undo previous paste before swapping with hotkey."}</span>
          </div>
          <div id="sw-swap" class="switch ${s.live_undo_swap ? "on" : ""}"><div class="switch-knob"></div></div>
        </div>
      `;

      document.getElementById("sw-autostart")?.addEventListener("click", () => {
        const next = !this.autostartEnabled;
        this.autostartEnabled = next;
        void this.actions.onToggleAutostart(next).then(() => this.render());
      });

      document.getElementById("sw-swap")?.addEventListener("click", () => {
        s.live_undo_swap = !s.live_undo_swap;
        void this.actions.onSaveSettings(s);
        this.render();
      });

      document.getElementById("sel-lang")?.addEventListener("change", (e) => {
        s.lang = (e.target as HTMLSelectElement).value as AppLang;
        void this.actions.onSaveSettings(s);
        this.render();
      });
    } else if (this.activeTab === "appearance") {
      const isCustom = !PRESET_COLORS.some(
        (c) => c.hex.toLowerCase() === s.accent.toLowerCase()
      );
      const customSwatchHtml = isCustom
        ? `<button class="swatch active" data-hex="${s.accent}" title="${s.accent}" style="background:${s.accent}"></button>`
        : "";
      const swatchesHtml =
        PRESET_COLORS.map(
          (c) =>
            `<button class="swatch ${s.accent.toLowerCase() === c.hex ? "active" : ""}" data-hex="${c.hex}" title="${c.name}" style="background:${c.hex}"></button>`
        ).join("") + customSwatchHtml;

      this.bodyEl.innerHTML = `
        <div class="setting-row" style="flex-direction:column; align-items:stretch; gap:10px;">
          <div class="setting-info">
            <span class="setting-title">${es ? "Color de acento" : "Accent color"}</span>
            <span class="setting-desc">${es ? "Elige un color o selecciona cualquier tono personalizado." : "Pick a preset or choose any custom color."}</span>
          </div>
          <div class="color-swatches">
            ${swatchesHtml}
            <label class="custom-color-wrap" title="${es ? "Color personalizado" : "Custom color"}">
              <input id="custom-accent" type="color" value="${s.accent}" />
              <span>+</span>
            </label>
          </div>
        </div>
        <div class="mini-demo">
          <span class="mini-demo-label">${es ? "Vista previa en vivo" : "Live preview"}</span>
          <div class="clip-row selected" style="background: var(--bg-row-active); box-shadow: inset 2px 0 0 var(--accent);">
            <span class="row-num" style="color: var(--accent); font-weight: 700;">1</span>
            <span class="row-title" style="color: var(--text-primary);">ClipStack · ${s.accent}</span>
          </div>
        </div>
      `;

      this.bodyEl.querySelectorAll<HTMLButtonElement>(".swatch").forEach((btn) => {
        btn.addEventListener("click", () => {
          s.accent = btn.dataset.hex ?? "#ff5a36";
          void this.actions.onSaveSettings(s);
          this.render();
        });
      });

      document.getElementById("custom-accent")?.addEventListener("input", (e) => {
        s.accent = (e.target as HTMLInputElement).value;
        document.documentElement.style.setProperty("--accent", s.accent);
      });

      document.getElementById("custom-accent")?.addEventListener("change", (e) => {
        s.accent = (e.target as HTMLInputElement).value;
        void this.actions.onSaveSettings(s);
        this.render();
      });
    } else if (this.activeTab === "hotkeys") {
      const rows: { key: keyof AppSettings["hotkeys"]; title: string; def: string }[] = [
        { key: "toggle", title: es ? "Abrir / cerrar ventana" : "Toggle window", def: "Alt + V" },
        { key: "prev", title: es ? "Cambiar al anterior" : "Swap previous", def: "Alt + Shift + Q" },
        { key: "next", title: es ? "Cambiar al siguiente" : "Swap next", def: "Alt + Shift + W" },
      ];

      this.bodyEl.innerHTML =
        rows
          .map(
            (r) => `
          <div class="setting-row">
            <div class="setting-info"><span class="setting-title">${r.title}</span></div>
            <div class="hotkey-controls">
              <button class="hotkey-btn ${this.recordingKey === r.key ? "recording" : ""}" data-hk="${r.key}">
                ${this.recordingKey === r.key ? (es ? "Presiona teclas..." : "Press keys...") : s.hotkeys[r.key]}
              </button>
              <button class="reset-btn" data-reset="${r.key}" data-def="${r.def}">${es ? "Restaurar" : "Reset"}</button>
            </div>
          </div>`
          )
          .join("") +
        `
        <div class="cheat-sheet">
          <span><kbd>${es ? "Espacio" : "Space"}</kbd> ${es ? "marcar varios" : "multi-select"}</span>
          <span><kbd>P</kbd> ${es ? "fijar" : "pin"}</span>
          <span><kbd>F2</kbd> ${es ? "renombrar" : "rename"}</span>
          <span><kbd>${es ? "Supr" : "Del"}</kbd> ${es ? "borrar" : "delete"}</span>
          <span><kbd>T</kbd> ${es ? "ver texto" : "view text"}</span>
        </div>`;

      this.bodyEl.querySelectorAll<HTMLButtonElement>(".hotkey-btn").forEach((btn) => {
        btn.addEventListener("click", () => {
          this.recordingKey = btn.dataset.hk as keyof AppSettings["hotkeys"];
          this.render();
        });
      });

      this.bodyEl.querySelectorAll<HTMLButtonElement>(".reset-btn").forEach((btn) => {
        btn.addEventListener("click", () => {
          const k = btn.dataset.reset as keyof AppSettings["hotkeys"];
          s.hotkeys[k] = btn.dataset.def ?? "Alt + V";
          this.recordingKey = null;
          void this.actions.onSaveSettings(s);
          this.render();
        });
      });
    } else if (this.activeTab === "privacy") {
      const tagsHtml = s.excluded_apps
        .map(
          (app, idx) =>
            `<span class="app-tag">${app} <button type="button" data-del-app="${idx}" title="Quitar">✕</button></span>`
        )
        .join("");

      this.bodyEl.innerHTML = `
        <div class="setting-row">
          <div class="setting-info">
            <span class="setting-title">${es ? "Ignorar contraseñas e incógnito" : "Ignore passwords & incognito"}</span>
            <span class="setting-desc">${es ? "No guarda copias de gestores de claves ni ventanas privadas." : "Skips password managers and private browser windows."}</span>
          </div>
          <div id="sw-priv" class="switch ${s.ignore_private ? "on" : ""}"><div class="switch-knob"></div></div>
        </div>
        <div class="setting-row" style="flex-direction:column; align-items:stretch; gap:4px;">
          <div class="setting-info">
            <span class="setting-title">${es ? "Apps o ventanas excluidas" : "Excluded apps or windows"}</span>
            <span class="setting-desc">${es ? "Si el título de la ventana contiene una de estas palabras, no la captura." : "Skip copies when the window title contains any of these."}</span>
          </div>
          <form id="exclude-form" class="exclude-form">
            <input id="exclude-input" class="exclude-input" type="text" placeholder="${es ? "Ej. Banco, Discord, Notion..." : "e.g. Bank, Discord, Notion..."}" />
            <button class="exclude-add-btn" type="submit">${es ? "Agregar" : "Add"}</button>
          </form>
          <div class="tag-list">${tagsHtml}</div>
        </div>
        <div class="setting-row danger-row">
          <div class="setting-info">
            <span class="setting-title">${es ? "Borrar todo el historial" : "Clear all history"}</span>
            <span class="setting-desc">${es ? "Elimina todos los textos y fotos del disco, incluidos los fijados." : "Deletes all clips and images from disk, including pinned."}</span>
          </div>
          <button id="danger-clear" class="danger-btn">${es ? "Vaciar todo" : "Clear all"}</button>
        </div>
      `;

      document.getElementById("sw-priv")?.addEventListener("click", () => {
        s.ignore_private = !s.ignore_private;
        void this.actions.onSaveSettings(s);
        this.render();
      });

      document.getElementById("exclude-form")?.addEventListener("submit", (e) => {
        e.preventDefault();
        const input = document.getElementById("exclude-input") as HTMLInputElement;
        const val = input.value.trim();
        if (val && !s.excluded_apps.includes(val)) {
          s.excluded_apps.push(val);
          void this.actions.onSaveSettings(s);
          this.render();
        }
      });

      this.bodyEl.querySelectorAll<HTMLButtonElement>("[data-del-app]").forEach((btn) => {
        btn.addEventListener("click", () => {
          s.excluded_apps.splice(Number(btn.dataset.delApp), 1);
          void this.actions.onSaveSettings(s);
          this.render();
        });
      });

      const clearBtn = document.getElementById("danger-clear") as HTMLButtonElement;
      clearBtn.addEventListener("click", () => {
        if (!this.confirmClear) {
          this.confirmClear = true;
          clearBtn.textContent = es ? "¿Seguro? Clic otra vez" : "Sure? Click again";
        } else {
          this.confirmClear = false;
          void this.actions.onClearEverything().then(() => {
            clearBtn.textContent = es ? "¡Borrado!" : "Cleared!";
            window.setTimeout(() => this.render(), 1000);
          });
        }
      });
    }
  }
}