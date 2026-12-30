import type { ClipItem } from "../types/clipboard";

export interface PreviewPaneActions {
  onToggleImageText: (item: ClipItem) => void;
  onCopyExtractedText: (item: ClipItem, btn: HTMLButtonElement) => void;
  onSubmitRename: (item: ClipItem, newTitle: string) => void;
  onCancelRename: (item: ClipItem) => void;
}

export interface PreviewRenderOptions {
  renamingId: number | null;
  showImageText: boolean;
}

function looksLikeCode(text: string): boolean {
  return text.includes("\n") && /[{};=>()]/.test(text);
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

export class PreviewPane {
  constructor(
    private readonly stageEl: HTMLElement,
    private readonly specsEl: HTMLElement,
    private readonly actions: PreviewPaneActions
  ) {}

  render(item: ClipItem | null, options: PreviewRenderOptions): void {
    this.stageEl.innerHTML = "";
    this.specsEl.innerHTML = "";

    if (!item) {
      const empty = document.createElement("div");
      empty.className = "empty-list";
      empty.textContent = "Sin vista previa";
      this.stageEl.appendChild(empty);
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
      if (options.showImageText && item.ocr_text) {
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
          this.actions.onToggleImageText(item);
        });

        const copyBtn = document.createElement("button");
        copyBtn.className = "extract-copy-btn";
        copyBtn.textContent = "Copiar texto";
        copyBtn.addEventListener("click", () => {
          this.actions.onCopyExtractedText(item, copyBtn);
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

        if (options.renamingId === item.id) {
          wrap.appendChild(this.buildRenameForm(item));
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
      if (options.renamingId === item.id) {
        wrap.appendChild(this.buildRenameForm(item));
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

    this.specsEl.append(specLeft, specRight);
    this.stageEl.appendChild(wrap);
  }

  private buildRenameForm(item: ClipItem): HTMLFormElement {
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
      this.actions.onSubmitRename(item, input.value);
    });

    input.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        this.actions.onCancelRename(item);
      }
    });

    form.append(input, saveBtn);

    window.setTimeout(() => {
      input.focus();
      input.select();
    }, 10);

    return form;
  }
}