import type { ClipItem } from "../types/clipboard";

export interface ContextMenuActions {
  onPaste: (item: ClipItem) => void;
  onToggleImageText: (item: ClipItem) => void;
  onCopyExtractedText: (item: ClipItem) => void;
  onTogglePin: (item: ClipItem) => void;
  onRename: (item: ClipItem) => void;
  onDelete: (item: ClipItem) => void;
}

export class ContextMenu {
  constructor(
    private readonly menuEl: HTMLElement,
    private readonly actions: ContextMenuActions
  ) {}

  isOpen(): boolean {
    return !this.menuEl.hidden;
  }

  close(): void {
    if (!this.menuEl.hidden) {
      this.menuEl.hidden = true;
      this.menuEl.innerHTML = "";
    }
  }

  open(
    item: ClipItem,
    clientX: number,
    clientY: number,
    showImageText: boolean
  ): void {
    this.menuEl.innerHTML = "";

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
      this.actions.onPaste(item);
    });
    this.menuEl.appendChild(pasteBtn);

    if (item.kind === "image" && item.ocr_text) {
      const toggleTextBtn = makeItem(
        showImageText ? "Volver a la foto" : "Ver texto de la foto",
        "T",
        () => {
          this.actions.onToggleImageText(item);
        }
      );
      const copyTextBtn = makeItem("Copiar texto de la foto", "", () => {
        this.actions.onCopyExtractedText(item);
      });
      this.menuEl.append(toggleTextBtn, copyTextBtn);
    }

    const pinBtn = makeItem(
      item.pinned ? "Desfijar" : "Fijar arriba",
      "P",
      () => {
        this.actions.onTogglePin(item);
      }
    );

    const renameBtn = makeItem("Renombrar", "F2", () => {
      this.actions.onRename(item);
    });

    const sep = document.createElement("div");
    sep.className = "ctx-sep";

    const delBtn = makeItem(
      "Eliminar",
      "Supr",
      () => {
        this.actions.onDelete(item);
      },
      true
    );

    this.menuEl.append(pinBtn, renameBtn, sep, delBtn);
    this.menuEl.hidden = false;

    const menuW = this.menuEl.offsetWidth || 210;
    const menuH = this.menuEl.offsetHeight || 190;
    const maxX = window.innerWidth - menuW - 8;
    const maxY = window.innerHeight - menuH - 8;

    this.menuEl.style.left = `${Math.max(8, Math.min(clientX, maxX))}px`;
    this.menuEl.style.top = `${Math.max(8, Math.min(clientY, maxY))}px`;
  }
}