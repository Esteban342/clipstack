import { getCurrentWindow } from "@tauri-apps/api/window";
import { createClipCard } from "./components/ClipCard";
import {
  fetchClips,
  onClipboardUpdated,
  onPopupOpened,
  pasteClip,
} from "./services/clipboardService";
import { ClipStore } from "./state/clipStore";
import type { ClipItem } from "./types/clipboard";

const store = new ClipStore();
const listEl = document.getElementById("clip-list") as HTMLElement;
const countEl = document.getElementById("clip-count") as HTMLElement;
const closeBtn = document.getElementById("close-btn") as HTMLButtonElement;

async function handlePaste(item: ClipItem | null): Promise<void> {
  if (!item) return;
  try {
    await pasteClip(item.id);
  } catch (err) {
    console.error("[ClipStack] Error al pegar:", err);
  }
}

function updateSelectionOnly(scrollIntoView: boolean): void {
  const selectedIndex = store.getSelectedIndex();
  const cards = listEl.querySelectorAll<HTMLElement>(".clip-card");
  cards.forEach((card, idx) => {
    card.classList.toggle("selected", idx === selectedIndex);
    if (idx === selectedIndex && scrollIntoView) {
      card.scrollIntoView({ block: "nearest" });
    }
  });
}

function render(scrollIntoView = false): void {
  const items = store.getItems();
  const selectedIndex = store.getSelectedIndex();
  countEl.textContent = String(items.length);
  listEl.innerHTML = "";

  if (items.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.innerHTML =
      "<strong>Tu almacén está vacío</strong><p>Copia textos o imágenes con Ctrl + C o toma capturas con Win + Shift + S.</p>";
    listEl.appendChild(empty);
    return;
  }

  items.forEach((item, index) => {
    const card = createClipCard(
      item,
      index,
      index === selectedIndex,
      (clickedItem) => {
        void handlePaste(clickedItem);
      },
      (hoveredIndex) => {
        store.setSelectedIndex(hoveredIndex);
        updateSelectionOnly(false);
      }
    );
    listEl.appendChild(card);

    if (index === selectedIndex && scrollIntoView) {
      card.scrollIntoView({ block: "nearest" });
    }
  });
}

// Rueda del mouse: cambia la tarjeta seleccionada como una ruleta rápida
let lastWheelAt = 0;
window.addEventListener(
  "wheel",
  (event: WheelEvent) => {
    event.preventDefault();
    const now = Date.now();
    if (now - lastWheelAt < 45 || Math.abs(event.deltaY) < 8) return;
    lastWheelAt = now;

    const delta = event.deltaY > 0 ? 1 : -1;
    store.moveSelection(delta);
    updateSelectionOnly(true);
  },
  { passive: false }
);

// Teclado rápido: flechas, Enter, números 1-9 y Escape
window.addEventListener("keydown", (event: KeyboardEvent) => {
  if (event.key === "ArrowDown") {
    event.preventDefault();
    store.moveSelection(1);
    updateSelectionOnly(true);
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
    store.moveSelection(-1);
    updateSelectionOnly(true);
    return;
  }

  if (event.key === "Enter") {
    event.preventDefault();
    void handlePaste(store.getSelectedItem());
    return;
  }

  if (event.key === "Escape") {
    event.preventDefault();
    void getCurrentWindow().hide();
    return;
  }

  if (/^[1-9]$/.test(event.key)) {
    event.preventDefault();
    const item = store.getByShortcutNumber(Number(event.key));
    void handlePaste(item);
  }
});

closeBtn.addEventListener("click", () => {
  void getCurrentWindow().hide();
});

async function init(): Promise<void> {
  const initialClips = await fetchClips();
  store.setItems(initialClips);
  render();

  await onClipboardUpdated((item) => {
    store.prependItem(item);
    render();
  });

  await onPopupOpened(async () => {
    const latest = await fetchClips();
    store.setItems(latest);
    store.resetSelection();
    render(true);
  });
}

void init();