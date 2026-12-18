import { getCurrentWindow } from "@tauri-apps/api/window";
import { createClipRow } from "./components/ClipCard";
import {
  deleteClip,
  fetchClips,
  onClipboardCleared,
  onClipboardUpdated,
  onPopupOpened,
  pasteClip,
  togglePinClip,
} from "./services/clipboardService";
import { ClipStore, type FilterKind } from "./state/clipStore";
import type { ClipItem } from "./types/clipboard";

const store = new ClipStore();
const paletteEl = document.getElementById("palette") as HTMLElement;
const listPaneEl = document.getElementById("list-pane") as HTMLElement;
const railEl = document.getElementById("selection-rail") as HTMLElement;
const rowsEl = document.getElementById("clip-rows") as HTMLElement;
const previewStageEl = document.getElementById("preview-stage") as HTMLElement;
const previewSpecsEl = document.getElementById("preview-specs") as HTMLElement;
const counterEl = document.getElementById("counter") as HTMLElement;
const searchInput = document.getElementById("search-input") as HTMLInputElement;
const filterTabs = document.querySelectorAll<HTMLButtonElement>(".filter-tab");
const contextMenuEl = document.getElementById("context-menu") as HTMLElement;

let isHiding = false;

function closeContextMenu(): void {
  if (!contextMenuEl.hidden) {
    contextMenuEl.hidden = true;
    contextMenuEl.innerHTML = "";
  }
}

function playOpenAnimation(): void {
  isHiding = false;
  closeContextMenu();
  paletteEl.classList.remove("is-closing", "is-open");
  void paletteEl.offsetWidth;
  paletteEl.classList.add("is-open");
}

function hideWithAnimation(): void {
  if (isHiding) return;
  closeContextMenu();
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
  if (!item) return;
  closeContextMenu();
  try {
    await pasteClip(item.id);
  } catch (err) {
    console.error("[ClipStack] Error al pegar:", err);
  }
}

async function handleTogglePin(item: ClipItem | null): Promise<void> {
  if (!item) return;
  closeContextMenu();
  const updated = await togglePinClip(item.id);
  store.setItems(updated);
  store.selectById(item.id);
  renderList(true);
}

async function handleDelete(item: ClipItem | null): Promise<void> {
  if (!item) return;
  closeContextMenu();
  const updated = await deleteClip(item.id);
  store.setItems(updated);
  renderList(true);
}

function openContextMenu(item: ClipItem, clientX: number, clientY: number): void {
  contextMenuEl.innerHTML = "";

  const makeItem = (
    label: string,
    hint: string,
    onClick: () => void,
    danger = false
  ): HTMLButtonElement => {
    const btn = document.createElement("button");
    btn.className = danger ? "ctx-item ctx-danger" : "ctx-item";
    const spanLabel = document.createElement("span");
    spanLabel.textContent = label;
    const kbd = document.createElement("kbd");
    kbd.textContent = hint;
    btn.append(spanLabel, kbd);
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      onClick();
    });
    return btn;
  };

  const pasteBtn = makeItem("Pegar ahora", "↵", () => {
    void handlePaste(item);
  });

  const pinBtn = makeItem(
    item.pinned ? "Desfijar" : "Fijar arriba",
    "P",
    () => {
      void handleTogglePin(item);
    }
  );

  const sep = document.createElement("div");
  sep.className = "ctx-sep";

  const delBtn = makeItem(
    "Eliminar",
    "Supr",
    () => {
      void handleDelete(item);
    },
    true
  );

  contextMenuEl.append(pasteBtn, pinBtn, sep, delBtn);
  contextMenuEl.hidden = false;

  const menuW = contextMenuEl.offsetWidth || 180;
  const menuH = contextMenuEl.offsetHeight || 120;
  const maxX = window.innerWidth - menuW - 8;
  const maxY = window.innerHeight - menuH - 8;

  contextMenuEl.style.left = `${Math.max(8, Math.min(clientX, maxX))}px`;
  contextMenuEl.style.top = `${Math.max(8, Math.min(clientY, maxY))}px`;
}

function looksLikeCode(text: string): boolean {
  return text.includes("\n") && /[{};=>()]/.test(text);
}

function renderPreview(item: ClipItem | null): void {
  previewStageEl.innerHTML = "";
  previewSpecsEl.innerHTML = "";

  if (!item) {
    const empty = document.createElement("div");
    empty.className = "empty-list";
    empty.textContent = "Sin vista previa";
    previewStageEl.appendChild(empty);
    return;
  }

  const wrap = document.createElement("div");
  wrap.className = "preview-animate";
  wrap.style.display = "flex";
  wrap.style.flexDirection = "column";
  wrap.style.flex = "1";
  wrap.style.minHeight = "0";

  const spec = document.createElement("span");
  spec.className = "spec-pill";

  if (item.kind === "image" && item.thumbnail_base64) {
    const box = document.createElement("div");
    box.className = "preview-image-box";

    const img = document.createElement("img");
    img.src = item.thumbnail_base64;
    img.alt = "Vista previa";

    box.appendChild(img);
    wrap.appendChild(box);

    spec.textContent =
      item.width && item.height ? `PNG · ${item.width}×${item.height}` : "PNG";
  } else {
    const isCode = looksLikeCode(item.full_text);
    const textDiv = document.createElement("div");
    textDiv.className = isCode ? "preview-text is-code" : "preview-text";
    textDiv.textContent = item.full_text;
    wrap.appendChild(textDiv);

    spec.textContent = `${isCode ? "Código" : "Texto"} · ${item.full_text.length}c`;
  }

  const actions = document.createElement("div");
  actions.className = "preview-actions";

  const pinBtn = document.createElement("button");
  pinBtn.className = item.pinned ? "spec-btn is-pinned" : "spec-btn";
  pinBtn.title = item.pinned ? "Desfijar (P)" : "Fijar arriba (P)";
  pinBtn.textContent = item.pinned ? "Fijado" : "Fijar";
  pinBtn.addEventListener("click", () => {
    void handleTogglePin(item);
  });

  const delBtn = document.createElement("button");
  delBtn.className = "spec-btn danger";
  delBtn.title = "Eliminar (Supr)";
  delBtn.textContent = "Borrar";
  delBtn.addEventListener("click", () => {
    void handleDelete(item);
  });

  actions.append(pinBtn, delBtn);
  previewSpecsEl.append(spec, actions);
  previewStageEl.appendChild(wrap);
}

function updateRailAndPreview(filtered: ClipItem[], shouldScroll: boolean): void {
  const selectedIndex = store.getSelectedIndex();

  if (filtered.length === 0) {
    railEl.style.opacity = "0";
    renderPreview(null);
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

  renderPreview(filtered[selectedIndex] ?? null);
}

function renderList(shouldScroll = false): void {
  const filtered = store.getFilteredItems();
  const selectedIndex = store.getSelectedIndex();
  counterEl.textContent = `${filtered.length} / 20`;
  rowsEl.innerHTML = "";

  if (filtered.length === 0) {
    railEl.style.opacity = "0";
    const empty = document.createElement("div");
    empty.className = "empty-list";
    const query = store.getSearchQuery();
    empty.textContent = query
      ? `Nada coincide con "${query}"`
      : "Copia textos o imágenes (Ctrl + C / Win + Shift + S)";
    rowsEl.appendChild(empty);
    renderPreview(null);
    return;
  }

  filtered.forEach((item, index) => {
    const row = createClipRow(
      item,
      index,
      index === selectedIndex,
      (clickedItem) => {
        void handlePaste(clickedItem);
      },
      (hoveredIndex) => {
        if (store.getSelectedIndex() !== hoveredIndex) {
          store.setSelectedIndex(hoveredIndex);
          updateRailAndPreview(filtered, false);
        }
      },
      (ctxItem, ctxIndex, event) => {
        store.setSelectedIndex(ctxIndex);
        updateRailAndPreview(filtered, false);
        openContextMenu(ctxItem, event.clientX, event.clientY);
      }
    );
    rowsEl.appendChild(row);
  });

  updateRailAndPreview(filtered, shouldScroll);
}

searchInput.addEventListener("input", () => {
  closeContextMenu();
  store.setSearchQuery(searchInput.value);
  renderList(true);
});

filterTabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    closeContextMenu();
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
    closeContextMenu();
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

window.addEventListener("click", () => {
  closeContextMenu();
});

window.addEventListener("contextmenu", (event) => {
  event.preventDefault();
});

window.addEventListener("keydown", (event: KeyboardEvent) => {
  const typingInSearch = document.activeElement === searchInput;

  if (event.key === "/" && !typingInSearch) {
    event.preventDefault();
    closeContextMenu();
    searchInput.focus();
    return;
  }

  if (event.key === "ArrowDown") {
    event.preventDefault();
    closeContextMenu();
    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;
    store.moveSelection(1);
    updateRailAndPreview(filtered, true);
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
    closeContextMenu();
    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;
    store.moveSelection(-1);
    updateRailAndPreview(filtered, true);
    return;
  }

  if (event.key === "Enter") {
    event.preventDefault();
    void handlePaste(store.getSelectedItem());
    return;
  }

  if (event.key === "Escape") {
    event.preventDefault();
    if (!contextMenuEl.hidden) {
      closeContextMenu();
    } else if (typingInSearch && searchInput.value) {
      searchInput.value = "";
      store.setSearchQuery("");
      searchInput.blur();
      renderList(true);
    } else {
      hideWithAnimation();
    }
    return;
  }

  if (!typingInSearch && event.key === "Delete") {
    event.preventDefault();
    void handleDelete(store.getSelectedItem());
    return;
  }

  if (!typingInSearch && event.key.toLowerCase() === "p") {
    event.preventDefault();
    void handleTogglePin(store.getSelectedItem());
    return;
  }

  if (!typingInSearch && /^[1-9]$/.test(event.key)) {
    event.preventDefault();
    const item = store.getByShortcutNumber(Number(event.key));
    void handlePaste(item);
  }
});

async function init(): Promise<void> {
  const initialClips = await fetchClips();
  store.setItems(initialClips);
  renderList();

  await onClipboardUpdated(async () => {
    const latest = await fetchClips();
    store.setItems(latest);
    renderList();
  });

  await onPopupOpened(async () => {
    const latest = await fetchClips();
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
    store.setItems([]);
    renderList();
  });
}

void init();