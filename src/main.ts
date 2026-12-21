import { getCurrentWindow } from "@tauri-apps/api/window";
import { createClipRow } from "./components/ClipCard";
import {
  copyOcrText,
  deleteClip,
  fetchClips,
  onClipboardCleared,
  onClipboardUpdated,
  onPopupOpened,
  pasteClip,
  renameClip,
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
const errorToastEl = document.getElementById("error-toast") as HTMLElement;

let isHiding = false;
let renamingId: number | null = null;
let showImageText = false;
let errorTimer: number | undefined;

function showErrorToast(message: string): void {
  errorToastEl.textContent = message;
  errorToastEl.hidden = false;
  window.clearTimeout(errorTimer);
  errorTimer = window.setTimeout(() => {
    errorToastEl.hidden = true;
  }, 3000);
}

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
  renamingId = null;
  showImageText = false;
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
  renamingId = null;
  try {
    await pasteClip(item.id);
  } catch (err) {
    showErrorToast(`No se pudo pegar: ${String(err)}`);
  }
}

async function handleCopyExtractedText(
  item: ClipItem | null,
  btn?: HTMLButtonElement
): Promise<void> {
  if (!item || !item.ocr_text) return;
  closeContextMenu();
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
  closeContextMenu();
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
  closeContextMenu();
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
  closeContextMenu();
  showImageText = false;
  renamingId = item.id;
  renderPreview(item);
}

function createBackArrowSvg(): SVGSVGElement {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("width", "13");
  svg.setAttribute("height", "13");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "2");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");

  const p1 = document.createElementNS(ns, "path");
  p1.setAttribute("d", "m12 19-7-7 7-7");
  const p2 = document.createElementNS(ns, "path");
  p2.setAttribute("d", "M19 12H5");
  svg.append(p1, p2);
  return svg;
}

function buildRenameForm(item: ClipItem): HTMLFormElement {
  const form = document.createElement("form");
  form.className = "rename-form";

  const input = document.createElement("input");
  input.className = "rename-input";
  input.type = "text";
  input.spellcheck = false;
  input.value = item.text_preview;
  input.placeholder = "Nuevo nombre (vacío = automático)";

  const saveBtn = document.createElement("button");
  saveBtn.className = "rename-btn";
  saveBtn.type = "submit";
  saveBtn.textContent = "OK";

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const newTitle = input.value;
    renamingId = null;
    renameClip(item.id, newTitle)
      .then((updated) => {
        store.setItems(updated);
        store.selectById(item.id);
        renderList(true);
      })
      .catch((err) => {
        showErrorToast(`Error al renombrar: ${String(err)}`);
      });
  });

  input.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      renamingId = null;
      renderPreview(item);
    }
  });

  form.append(input, saveBtn);

  window.setTimeout(() => {
    input.focus();
    input.select();
  }, 10);

  return form;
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
    btn.appendChild(spanLabel);
    if (hint) {
      const kbd = document.createElement("kbd");
      kbd.textContent = hint;
      btn.appendChild(kbd);
    }
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      onClick();
    });
    return btn;
  };

  const pasteBtn = makeItem("Pegar ahora", "↵", () => {
    void handlePaste(item);
  });

  contextMenuEl.appendChild(pasteBtn);

  if (item.kind === "image" && item.ocr_text) {
    const toggleTextBtn = makeItem(
      showImageText ? "Volver a la foto" : "Ver texto de la foto",
      "T",
      () => {
        closeContextMenu();
        showImageText = !showImageText;
        renderPreview(item);
      }
    );
    const copyTextBtn = makeItem("Copiar texto de la foto", "", () => {
      void handleCopyExtractedText(item);
    });
    contextMenuEl.append(toggleTextBtn, copyTextBtn);
  }

  const pinBtn = makeItem(
    item.pinned ? "Desfijar" : "Fijar arriba",
    "P",
    () => {
      void handleTogglePin(item);
    }
  );

  const renameBtn = makeItem("Renombrar", "F2", () => {
    startRename(item);
  });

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

  contextMenuEl.append(pinBtn, renameBtn, sep, delBtn);
  contextMenuEl.hidden = false;

  const menuW = contextMenuEl.offsetWidth || 210;
  const menuH = contextMenuEl.offsetHeight || 190;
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

  const specLeft = document.createElement("span");
  specLeft.className = "spec-pill";

  const specRight = document.createElement("span");

  if (item.kind === "image" && item.thumbnail_base64) {
    if (showImageText && item.ocr_text) {
      const box = document.createElement("div");
      box.className = "extract-box";

      const header = document.createElement("div");
      header.className = "extract-header";

      const backBtn = document.createElement("button");
      backBtn.className = "extract-back-btn";
      backBtn.title = "Volver a la foto (T / Esc)";
      const backLabel = document.createElement("span");
      backLabel.textContent = "Volver a la foto";
      backBtn.append(createBackArrowSvg(), backLabel);
      backBtn.addEventListener("click", () => {
        showImageText = false;
        renderPreview(item);
      });

      const copyBtn = document.createElement("button");
      copyBtn.className = "extract-copy-btn";
      copyBtn.textContent = "Copiar texto";
      copyBtn.addEventListener("click", () => {
        void handleCopyExtractedText(item, copyBtn);
      });

      const body = document.createElement("div");
      body.className = "extract-body";
      body.textContent = item.ocr_text;

      header.append(backBtn, copyBtn);
      box.append(header, body);
      wrap.appendChild(box);

      specLeft.textContent = `${item.ocr_text.length} caracteres`;
      specRight.textContent = "T / Esc volver";
    } else {
      const box = document.createElement("div");
      box.className = "preview-image-box";

      const img = document.createElement("img");
      img.src = item.thumbnail_base64;
      img.alt = "Vista previa";

      box.appendChild(img);
      wrap.appendChild(box);

      if (renamingId === item.id) {
        wrap.appendChild(buildRenameForm(item));
      } else {
        const caption = document.createElement("p");
        caption.className = "preview-caption";
        caption.textContent = item.text_preview;
        wrap.appendChild(caption);
      }

      specLeft.textContent =
        item.width && item.height ? `PNG · ${item.width}×${item.height}` : "PNG";
      specRight.textContent = item.ocr_text ? "Tiene texto (T)" : `#${item.id}`;
    }
  } else {
    if (renamingId === item.id) {
      wrap.appendChild(buildRenameForm(item));
    }

    const isCode = looksLikeCode(item.full_text);
    const textDiv = document.createElement("div");
    textDiv.className = isCode ? "preview-text is-code" : "preview-text";
    textDiv.textContent = item.full_text;
    wrap.appendChild(textDiv);

    const linesCount = item.full_text.split("\n").length;
    specLeft.textContent = `${isCode ? "Código" : "Texto"} · ${item.full_text.length}c`;
    specRight.textContent = `${linesCount} ${linesCount === 1 ? "línea" : "líneas"}`;
  }

  previewSpecsEl.append(specLeft, specRight);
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
        openContextMenu(ctxItem, event.clientX, event.clientY);
      }
    );
    rowsEl.appendChild(row);
  });

  updateRailAndPreview(filtered, shouldScroll);
}

searchInput.addEventListener("input", () => {
  closeContextMenu();
  renamingId = null;
  showImageText = false;
  store.setSearchQuery(searchInput.value);
  renderList(true);
});

filterTabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    closeContextMenu();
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
    closeContextMenu();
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

window.addEventListener("click", () => {
  closeContextMenu();
});

window.addEventListener("contextmenu", (event) => {
  event.preventDefault();
});

window.addEventListener("keydown", (event: KeyboardEvent) => {
  const activeEl = document.activeElement;
  const typingInSearch = activeEl === searchInput;
  const typingInInput = activeEl instanceof HTMLInputElement;

  if (typingInInput && !typingInSearch) {
    return;
  }

  if (event.key === "/" && !typingInInput) {
    event.preventDefault();
    closeContextMenu();
    searchInput.focus();
    return;
  }

  if (event.key === "ArrowDown") {
    event.preventDefault();
    closeContextMenu();
    showImageText = false;
    const filtered = store.getFilteredItems();
    if (filtered.length === 0) return;
    store.moveSelection(1);
    updateRailAndPreview(filtered, true);
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
    closeContextMenu();
    showImageText = false;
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
    } else if (showImageText) {
      showImageText = false;
      renderPreview(store.getSelectedItem());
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
      closeContextMenu();
      showImageText = !showImageText;
      renderPreview(selected);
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
    const initialClips = await fetchClips();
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
    renamingId = null;
    showImageText = false;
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
    store.setItems([]);
    renderList();
  });
}

void init();