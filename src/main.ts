import { getCurrentWindow } from "@tauri-apps/api/window";
import { createClipRow } from "./components/ClipCard";
import {
  fetchClips,
  onClipboardCleared,
  onClipboardUpdated,
  onPopupOpened,
  pasteClip,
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

let isHiding = false;

function playOpenAnimation(): void {
  isHiding = false;
  paletteEl.classList.remove("is-closing", "is-open");
  void paletteEl.offsetWidth;
  paletteEl.classList.add("is-open");
}

function hideWithAnimation(): void {
  if (isHiding) return;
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
  try {
    await pasteClip(item.id);
  } catch (err) {
    console.error("[ClipStack] Error al pegar:", err);
  }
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

  if (item.kind === "image" && item.thumbnail_base64) {
    const box = document.createElement("div");
    box.className = "preview-image-box";

    const img = document.createElement("img");
    img.src = item.thumbnail_base64;
    img.alt = "Vista previa";

    box.appendChild(img);
    wrap.appendChild(box);

    const spec = document.createElement("span");
    spec.className = "spec-pill";
    spec.textContent =
      item.width && item.height ? `PNG · ${item.width}×${item.height} px` : "Imagen PNG";

    const idInfo = document.createElement("span");
    idInfo.textContent = `#${item.id}`;

    previewSpecsEl.append(spec, idInfo);
  } else {
    const isCode = looksLikeCode(item.full_text);
    const textDiv = document.createElement("div");
    textDiv.className = isCode ? "preview-text is-code" : "preview-text";
    textDiv.textContent = item.full_text;
    wrap.appendChild(textDiv);

    const linesCount = item.full_text.split("\n").length;
    const spec = document.createElement("span");
    spec.className = "spec-pill";
    spec.textContent = `${isCode ? "Código" : "Texto limpio"} · ${item.full_text.length} chars`;

    const linesInfo = document.createElement("span");
    linesInfo.textContent = `${linesCount} ${linesCount === 1 ? "línea" : "líneas"}`;

    previewSpecsEl.append(spec, linesInfo);
  }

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
      }
    );
    rowsEl.appendChild(row);
  });

  updateRailAndPreview(filtered, shouldScroll);
}

searchInput.addEventListener("input", () => {
  store.setSearchQuery(searchInput.value);
  renderList(true);
});

filterTabs.forEach((tab) => {
  tab.addEventListener("click", () => {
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

window.addEventListener("keydown", (event: KeyboardEvent) => {
  const typingInSearch = document.activeElement === searchInput;

  if (event.key === "/" && !typingInSearch) {
    event.preventDefault();
    searchInput.focus();
    return;
  }

  if (event.key === "ArrowDown") {
    event.preventDefault();
    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;
    store.moveSelection(1);
    updateRailAndPreview(filtered, true);
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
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
    if (typingInSearch && searchInput.value) {
      searchInput.value = "";
      store.setSearchQuery("");
      searchInput.blur();
      renderList(true);
    } else {
      hideWithAnimation();
    }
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

  await onClipboardUpdated((item) => {
    store.prependItem(item);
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

    await onClipboardCleared(() => {
    store.setItems([]);
    renderList();
  });
  
    store.setItems(latest);
    store.resetSelection();
    renderList(true);
    playOpenAnimation();
  });
}

void init();