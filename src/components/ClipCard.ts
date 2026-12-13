import type { ClipItem } from "../types/clipboard";

export function createClipCard(
  item: ClipItem,
  index: number,
  isSelected: boolean,
  onPaste: (item: ClipItem) => void,
  onSelect: (index: number) => void
): HTMLElement {
  const card = document.createElement("article");
  card.className = isSelected ? "clip-card selected" : "clip-card";
  card.dataset.index = String(index);

  const badge = document.createElement("span");
  badge.className = "clip-index";
  badge.textContent = index < 9 ? String(index + 1) : "•";

  const body = document.createElement("div");
  body.className = "clip-body";

  if (item.kind === "image" && item.thumbnail_base64) {
    const imgWrap = document.createElement("div");
    imgWrap.className = "clip-image-wrap";

    const img = document.createElement("img");
    img.className = "clip-thumb";
    img.src = item.thumbnail_base64;
    img.alt = "Miniatura copiada";

    const info = document.createElement("div");
    info.className = "clip-body";

    const tag = document.createElement("span");
    tag.className = "clip-tag img-tag";
    tag.textContent = "IMAGEN";

    const dims = document.createElement("span");
    dims.className = "clip-dims";
    dims.textContent =
      item.width && item.height ? `${item.width} × ${item.height} px` : "Imagen";

    info.append(tag, dims);
    imgWrap.append(img, info);
    body.appendChild(imgWrap);
  } else {
    const textEl = document.createElement("p");
    textEl.className = "clip-text";
    textEl.textContent = item.text_preview;

    const meta = document.createElement("div");
    meta.className = "clip-meta";

    const tag = document.createElement("span");
    tag.className = "clip-tag";
    tag.textContent = "TEXTO";

    meta.appendChild(tag);
    body.append(textEl, meta);
  }

  card.append(badge, body);

  card.addEventListener("mouseenter", () => {
    onSelect(index);
  });

  card.addEventListener("click", () => {
    onPaste(item);
  });

  return card;
}