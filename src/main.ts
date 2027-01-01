import { getCurrentWindow } from "@tauri-apps/api/window";
import { createClipRow } from "./components/ClipCard";
import { ContextMenu } from "./components/ContextMenu";
import { PreviewPane } from "./components/PreviewPane";
import { SettingsView } from "./components/SettingsView";
import {
  copyOcrText,
  deleteClip,
  fetchClips,
  onClipboardCleared,
  onClipboardUpdated,
  onPopupOpened,
  pasteClip,
  pasteMultipleClips,
  renameClip,
  togglePinClip,
} from "./services/clipboardService";
import {
  clearEverything,
  fetchAutostart,
  fetchSettings,
  saveSettings,
  updateAutostart,
} from "./services/settingsService";
import { ClipStore, type FilterKind } from "./state/clipStore";
import type { ClipItem } from "./types/clipboard";
import type { AppSettings } from "./types/settings";

const store = new ClipStore();
const paletteEl = document.getElementById("palette") as HTMLElement;
const mainViewEl = document.getElementById("main-view") as HTMLElement;
const settingsViewEl = document.getElementById("settings-view") as HTMLElement;
const settingsBodyEl = document.getElementById("settings-body") as HTMLElement;
const openSettingsBtn = document.getElementById("open-settings-btn") as HTMLButtonElement;
const backSettingsBtn = document.getElementById("back-settings-btn") as HTMLButtonElement;
const settingsTabBtns = document.querySelectorAll<HTMLButtonElement>(".settings-tab");
const listPaneEl = document.getElementById("list-pane") as HTMLElement;
const railEl = document.getElementById("selection-rail") as HTMLElement;
const rowsEl = document.getElementById("clip-rows") as HTMLElement;
const previewStageEl = document.getElementById("preview-stage") as HTMLElement;
const previewSpecsEl = document.getElementById("preview-specs") as HTMLElement;
const counterEl = document.getElementById("counter") as HTMLElement;
const searchInput = document.getElementById("search-input") as HTMLInputElement;
const filterTabs = document.querySelectorAll<HTMLButtonElement>(".filter-tab");
const contextMenuEl = document.getElementById("context-menu") as HTMLElement;
const errorToastEl = document.getElementById("error-toast") as HTMLElement;

let isHiding = false;
let renamingId: number | null = null;
let showImageText = false;
let errorTimer: number | undefined;
let currentSettings: AppSettings | null = null;

function showErrorToast(message: string): void {
  errorToastEl.textContent = message;
  errorToastEl.hidden = false;
  window.clearTimeout(errorTimer);
  errorTimer = window.setTimeout(() => {
    errorToastEl.hidden = true;
  }, 3000);
}

function applyAppearanceAndLang(settings: AppSettings): void {
  document.documentElement.style.setProperty("--accent", settings.accent);
  const es = settings.lang === "es";
  searchInput.placeholder = es
    ? "Buscar en el historial... (presiona /)"
    : "Search history... (press /)";

  const setText = (id: string, val: string) => {
    const el = document.getElementById(id);
    if (el) el.textContent = val;
  };
  setText("hint-paste", es ? "pegar" : "paste");
  setText("hint-pin", es ? "fijar" : "pin");
  setText("hint-del", es ? "borrar" : "delete");
  setText("hint-ctx", es ? "Clic der." : "Right click");
  setText("settings-back-label", es ? "Volver" : "Back");

  filterTabs.forEach((t) => {
    if (t.dataset.filter === "all") t.textContent = es ? "Todo" : "All";
    if (t.dataset.filter === "text") t.textContent = es ? "Texto" : "Text";
    if (t.dataset.filter === "image") t.textContent = es ? "Fotos" : "Photos";
  });

  settingsTabBtns.forEach((t) => {
    if (t.dataset.tab === "general") t.textContent = "General";
    if (t.dataset.tab === "appearance") t.textContent = es ? "Apariencia" : "Appearance";
    if (t.dataset.tab === "hotkeys") t.textContent = es ? "Atajos" : "Shortcuts";
    if (t.dataset.tab === "privacy") t.textContent = es ? "Privacidad" : "Privacy";
  });
}

const settingsView = new SettingsView(
  settingsViewEl,
  settingsBodyEl,
  backSettingsBtn,
  settingsTabBtns,
  {
    onClose: () => {
      mainViewEl.hidden = false;
    },
    onSaveSettings: async (next) => {
      try {
        const saved = await saveSettings(next);
        currentSettings = saved;
        applyAppearanceAndLang(saved);
      } catch (err) {
        showErrorToast(`Error en ajustes: ${String(err)}`);
      }
    },
    onToggleAutostart: async (enabled) => {
      try {
        await updateAutostart(enabled);
      } catch (err) {
        showErrorToast(`Error cambiando autostart: ${String(err)}`);
      }
    },
    onClearEverything: async () => {
      try {
        await clearEverything();
      } catch (err) {
        showErrorToast(`Error al vaciar: ${String(err)}`);
      }
    },
  }
);

async function openSettings(): Promise<void> {
  contextMenu.close();
  const [settings, autostart] = await Promise.all([
    fetchSettings(),
    fetchAutostart(),
  ]);
  currentSettings = settings;
  mainViewEl.hidden = true;
  settingsView.open(settings, autostart);
}

openSettingsBtn.addEventListener("click", () => {
  void openSettings();
});

const contextMenu = new ContextMenu(contextMenuEl, {
  onPaste: (item) => void handlePaste(item),
  onToggleImageText: (item) => {
    contextMenu.close();
    showImageText = !showImageText;
    renderCurrentPreview(item);
  },
  onCopyExtractedText: (item) => void handleCopyExtractedText(item),
  onTogglePin: (item) => void handleTogglePin(item),
  onRename: (item) => startRename(item),
  onDelete: (item) => void handleDelete(item),
});

const previewPane = new PreviewPane(previewStageEl, previewSpecsEl, {
  onToggleImageText: (item) => {
    showImageText = !showImageText;
    renderCurrentPreview(item);
  },
  onCopyExtractedText: (item, btn) => void handleCopyExtractedText(item, btn),
  onSubmitRename: (item, newTitle) => {
    renamingId = null;
    renameClip(item.id, newTitle)
      .then((updated) => {
        store.setItems(updated);
        store.selectById(item.id);
        renderList(true);
      })
      .catch((err) => showErrorToast(`Error al renombrar: ${String(err)}`));
  },
  onCancelRename: (item) => {
    renamingId = null;
    renderCurrentPreview(item);
  },
});

function renderCurrentPreview(item: ClipItem | null): void {
  previewPane.render(item, { renamingId, showImageText });
}

function playOpenAnimation(): void {
  isHiding = false;
  contextMenu.close();
  paletteEl.classList.remove("is-closing", "is-open");
  void paletteEl.offsetWidth;
  paletteEl.classList.add("is-open");
}

function hideWithAnimation(): void {
  if (isHiding) return;
  contextMenu.close();
  renamingId = null;
  showImageText = false;
  store.clearMultiSelect();
  isHiding = true;
  paletteEl.classList.remove("is-open");
  paletteEl.classList.add("is-closing");
  window.setTimeout(() => {
    isHiding = false;
    paletteEl.classList.remove("is-closing");
    void getCurrentWindow().hide();
  }, 115);
}

async function handlePaste(item: ClipItem | null): Promise<void> {
  contextMenu.close();
  renamingId = null;
  const multiIds = store.getMultiSelectedIds();
  if (multiIds.length > 0) {
    store.clearMultiSelect();
    try {
      await pasteMultipleClips(multiIds);
    } catch (err) {
      showErrorToast(`No se pudo pegar la selección: ${String(err)}`);
    }
    return;
  }

  if (!item) return;
  try {
    await pasteClip(item.id);
  } catch (err) {
    showErrorToast(`No se pudo pegar: ${String(err)}`);
  }
}

function handleToggleMultiSelect(item: ClipItem | null): void {
  if (!item) return;
  if (!store.toggleMultiSelect(item)) {
    showErrorToast("La selección múltiple solo funciona con textos");
    return;
  }
  renderList();
}

async function handleCopyExtractedText(
  item: ClipItem | null,
  btn?: HTMLButtonElement
): Promise<void> {
  if (!item || !item.ocr_text) return;
  contextMenu.close();
  try {
    await copyOcrText(item.id);
    if (btn) {
      btn.textContent = "¡Copiado!";
      btn.classList.add("copied");
      window.setTimeout(() => {
        btn.textContent = "Copiar texto";
        btn.classList.remove("copied");
      }, 1400);
    }
  } catch (err) {
    showErrorToast(`No se pudo copiar el texto: ${String(err)}`);
  }
}

async function handleTogglePin(item: ClipItem | null): Promise<void> {
  if (!item) return;
  contextMenu.close();
  renamingId = null;
  try {
    const updated = await togglePinClip(item.id);
    store.setItems(updated);
    store.selectById(item.id);
    renderList(true);
  } catch (err) {
    showErrorToast(`Error al fijar: ${String(err)}`);
  }
}

async function handleDelete(item: ClipItem | null): Promise<void> {
  if (!item) return;
  contextMenu.close();
  renamingId = null;
  showImageText = false;
  try {
    const updated = await deleteClip(item.id);
    store.setItems(updated);
    renderList(true);
  } catch (err) {
    showErrorToast(`Error al eliminar: ${String(err)}`);
  }
}

function startRename(item: ClipItem | null): void {
  if (!item) return;
  contextMenu.close();
  showImageText = false;
  renamingId = item.id;
  renderCurrentPreview(item);
}

function updateRailAndPreview(filtered: ClipItem[], shouldScroll: boolean): void {
  const selectedIndex = store.getSelectedIndex();

  if (filtered.length === 0) {
    railEl.style.opacity = "0";
    renderCurrentPreview(null);
    return;
  }

  railEl.style.opacity = "1";
  railEl.style.transform = `translateY(${selectedIndex * 42}px)`;

  const rows = rowsEl.querySelectorAll<HTMLElement>(".clip-row");
  rows.forEach((row, idx) => {
    row.classList.toggle("selected", idx === selectedIndex);
    if (idx === selectedIndex && shouldScroll) {
      row.scrollIntoView({ block: "nearest" });
    }
  });

  renderCurrentPreview(filtered[selectedIndex] ?? null);
}

function renderList(shouldScroll = false): void {
  const filtered = store.getFilteredItems();
  const selectedIndex = store.getSelectedIndex();
  const multiCount = store.getMultiSelectedIds().length;
  const es = currentSettings?.lang !== "en";
  counterEl.textContent =
    multiCount > 0
      ? `${multiCount} ${es ? "seleccionados" : "selected"} · ↵`
      : `${filtered.length} / 50`;
  rowsEl.innerHTML = "";

  if (filtered.length === 0) {
    railEl.style.opacity = "0";
    const empty = document.createElement("div");
    empty.className = "empty-list";
    const query = store.getSearchQuery();
    empty.textContent = query
      ? `${es ? "Nada coincide con" : "No results for"} "${query}"`
      : es
        ? "Copia textos o imágenes (Ctrl + C / Win + Shift + S)"
        : "Copy text or images (Ctrl + C / Win + Shift + S)";
    rowsEl.appendChild(empty);
    renderCurrentPreview(null);
    return;
  }

  filtered.forEach((item, index) => {
    const row = createClipRow(
      item,
      index,
      index === selectedIndex,
      store.isMultiSelected(item.id),
      (clickedItem, event) => {
        if (event.ctrlKey) {
          handleToggleMultiSelect(clickedItem);
          return;
        }
        void handlePaste(clickedItem);
      },
      (hoveredIndex) => {
        if (renamingId !== null) return;
        if (store.getSelectedIndex() !== hoveredIndex) {
          showImageText = false;
          store.setSelectedIndex(hoveredIndex);
          updateRailAndPreview(filtered, false);
        }
      },
      (ctxItem, ctxIndex, event) => {
        renamingId = null;
        if (store.getSelectedIndex() !== ctxIndex) {
          showImageText = false;
        }
        store.setSelectedIndex(ctxIndex);
        updateRailAndPreview(filtered, false);
        contextMenu.open(ctxItem, event.clientX, event.clientY, showImageText);
      }
    );
    rowsEl.appendChild(row);
  });

  updateRailAndPreview(filtered, shouldScroll);
}

searchInput.addEventListener("input", () => {
  contextMenu.close();
  renamingId = null;
  showImageText = false;
  store.setSearchQuery(searchInput.value);
  renderList(true);
});

filterTabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    contextMenu.close();
    renamingId = null;
    showImageText = false;
    filterTabs.forEach((t) => t.classList.remove("active"));
    tab.classList.add("active");
    const nextFilter = (tab.dataset.filter as FilterKind) ?? "all";
    store.setFilter(nextFilter);
    renderList(true);
  });
});

let lastWheelAt = 0;
listPaneEl.addEventListener(
  "wheel",
  (event: WheelEvent) => {
    event.preventDefault();
    contextMenu.close();
    renamingId = null;
    showImageText = false;
    const now = Date.now();
    if (now - lastWheelAt < 40 || Math.abs(event.deltaY) < 8) return;
    lastWheelAt = now;

    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;

    const delta = event.deltaY > 0 ? 1 : -1;
    store.moveSelection(delta);
    updateRailAndPreview(filtered, true);
  },
  { passive: false }
);

window.addEventListener("click", () => contextMenu.close());
window.addEventListener("contextmenu", (event) => event.preventDefault());

window.addEventListener("keydown", (event: KeyboardEvent) => {
  if (settingsView.isOpen()) {
    if (settingsView.handleKeyDown(event)) return;
    if (event.key === "Escape" || (event.ctrlKey && event.key === ",")) {
      event.preventDefault();
      settingsView.close();
    }
    return;
  }

  if (event.ctrlKey && event.key === ",") {
    event.preventDefault();
    void openSettings();
    return;
  }

  const activeEl = document.activeElement;
  const typingInSearch = activeEl === searchInput;
  const typingInInput = activeEl instanceof HTMLInputElement;

  if (typingInInput && !typingInSearch) return;

  if (event.key === "/" && !typingInInput) {
    event.preventDefault();
    contextMenu.close();
    searchInput.focus();
    return;
  }

  if (event.key === "ArrowDown") {
    event.preventDefault();
    contextMenu.close();
    showImageText = false;
    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;
    store.moveSelection(1);
    updateRailAndPreview(filtered, true);
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
    contextMenu.close();
    showImageText = false;
    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;
    store.moveSelection(-1);
    updateRailAndPreview(filtered, true);
    return;
  }

  if (!typingInInput && event.key === " ") {
    event.preventDefault();
    contextMenu.close();
    handleToggleMultiSelect(store.getSelectedItem());
    return;
  }

  if (event.key === "Enter") {
    event.preventDefault();
    void handlePaste(store.getSelectedItem());
    return;
  }

  if (event.key === "Escape") {
    event.preventDefault();
    if (contextMenu.isOpen()) {
      contextMenu.close();
    } else if (store.getMultiSelectedIds().length > 0) {
      store.clearMultiSelect();
      renderList();
    } else if (typingInSearch && searchInput.value) {
      searchInput.value = "";
      store.setSearchQuery("");
      searchInput.blur();
      renderList(true);
    } else if (showImageText) {
      showImageText = false;
      renderCurrentPreview(store.getSelectedItem());
    } else {
      hideWithAnimation();
    }
    return;
  }

  if (!typingInInput && event.key === "F2") {
    event.preventDefault();
    startRename(store.getSelectedItem());
    return;
  }

  if (!typingInInput && event.key === "Delete") {
    event.preventDefault();
    void handleDelete(store.getSelectedItem());
    return;
  }

  if (!typingInInput && event.key.toLowerCase() === "p") {
    event.preventDefault();
    void handleTogglePin(store.getSelectedItem());
    return;
  }

  if (!typingInInput && event.key.toLowerCase() === "t") {
    const selected = store.getSelectedItem();
    if (selected && selected.kind === "image" && selected.ocr_text) {
      event.preventDefault();
      contextMenu.close();
      showImageText = !showImageText;
      renderCurrentPreview(selected);
    }
    return;
  }

  if (!typingInInput && /^[1-9]$/.test(event.key)) {
    event.preventDefault();
    const item = store.getByShortcutNumber(Number(event.key));
    void handlePaste(item);
  }
});

async function init(): Promise<void> {
  try {
    const [initialClips, settings] = await Promise.all([
      fetchClips(),
      fetchSettings(),
    ]);
    currentSettings = settings;
    applyAppearanceAndLang(settings);
    store.setItems(initialClips);
    renderList();
  } catch (err) {
    showErrorToast(`No se pudo cargar el historial: ${String(err)}`);
  }

  await onClipboardUpdated(async () => {
    if (renamingId !== null) return;
    const latest = await fetchClips();
    store.setItems(latest);
    renderList();
  });

  await onPopupOpened(async () => {
    const latest = await fetchClips();
    if (settingsView.isOpen()) settingsView.close();
    renamingId = null;
    showImageText = false;
    store.clearMultiSelect();
    searchInput.value = "";
    searchInput.blur();
    store.setSearchQuery("");
    store.setFilter("all");
    filterTabs.forEach((t) =>
      t.classList.toggle("active", t.dataset.filter === "all")
    );
    store.setItems(latest);
    store.resetSelection();
    renderList(true);
    playOpenAnimation();
  });

  await onClipboardCleared(() => {
    renamingId = null;
    showImageText = false;
    store.clearMultiSelect();
    store.setItems([]);
    renderList();
  });
}

void init();