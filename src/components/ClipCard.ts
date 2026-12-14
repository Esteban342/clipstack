import type { ClipItem, ClipKind } from "../types/clipboard";

function createRowIcon(kind: ClipKind): SVGSVGElement {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("class", "row-icon");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.8");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");

  if (kind === "image") {
    const rect = document.createElementNS(ns, "rect");
    rect.setAttribute("width", "18");
    rect.setAttribute("height", "18");
    rect.setAttribute("x", "3");
    rect.setAttribute("y", "3");
    rect.setAttribute("rx", "2");

    const circle = document.createElementNS(ns, "circle");
    circle.setAttribute("cx", "9");
    circle.setAttribute("cy", "9");
    circle.setAttribute("r", "2");

    const path = document.createElementNS(ns, "path");
    path.setAttribute("d", "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21");

    svg.append(rect, circle, path);
  } else {
    const p1 = document.createElementNS(ns, "path");
    p1.setAttribute("d", "M17 6H3");
    const p2 = document.createElementNS(ns, "path");
    p2.setAttribute("d", "M21 12H3");
    const p3 = document.createElementNS(ns, "path");
    p3.setAttribute("d", "M15.1 18H3");
    svg.append(p1, p2, p3);
  }

  return svg;
}

export function createClipRow(
  item: ClipItem,
  index: number,
  isSelected: boolean,
  onPaste: (item: ClipItem) => void,
  onHover: (index: number) => void
): HTMLElement {
  const row = document.createElement("div");
  row.className = isSelected ? "clip-row selected" : "clip-row";

  const num = document.createElement("span");
  num.className = "row-num";
  num.textContent = index < 9 ? String(index + 1) : "·";

  const icon = createRowIcon(item.kind);

  const title = document.createElement("span");
  title.className = "row-title";
  title.textContent = item.text_preview;

  const meta = document.createElement("span");
  meta.className = "row-meta";
  if (item.kind === "image" && item.width && item.height) {
    meta.textContent = `${item.width}×${item.height}`;
  } else {
    meta.textContent = `${item.full_text.length}c`;
  }

  row.append(num, icon, title, meta);

  row.addEventListener("mouseenter", () => {
    onHover(index);
  });

  row.addEventListener("click", () => {
    onPaste(item);
  });

  return row;
}