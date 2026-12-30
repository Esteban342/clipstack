import type { ClipItem, ClipKind } from "../types/clipboard";

export type FilterKind = "all" | ClipKind;

function normalizeForSearch(text: string): string {
  return text
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();
}

export class ClipStore {
  private items: ClipItem[] = [];
  private filter: FilterKind = "all";
  private searchQuery = "";
  private selectedIndex = 0;
  private multiSelectedIds: number[] = [];

  setItems(items: ClipItem[]): void {
    this.items = items;
    const validIds = new Set(items.map((i) => i.id));
    this.multiSelectedIds = this.multiSelectedIds.filter((id) =>
      validIds.has(id)
    );
    this.clampSelection();
  }

  setFilter(filter: FilterKind): void {
    this.filter = filter;
    this.selectedIndex = 0;
  }

  setSearchQuery(query: string): void {
    this.searchQuery = query.trim();
    this.selectedIndex = 0;
  }

  getSearchQuery(): string {
    return this.searchQuery;
  }

  toggleMultiSelect(item: ClipItem): boolean {
    if (item.kind !== "text") return false;
    const exists = this.multiSelectedIds.includes(item.id);
    if (exists) {
      this.multiSelectedIds = this.multiSelectedIds.filter(
        (id) => id !== item.id
      );
    } else {
      this.multiSelectedIds = [...this.multiSelectedIds, item.id];
    }
    return true;
  }

  isMultiSelected(id: number): boolean {
    return this.multiSelectedIds.includes(id);
  }

  getMultiSelectedIds(): number[] {
    return this.multiSelectedIds;
  }

  clearMultiSelect(): void {
    this.multiSelectedIds = [];
  }

  getFilteredItems(): ClipItem[] {
    const words = normalizeForSearch(this.searchQuery)
      .split(/\s+/)
      .filter(Boolean);

    return this.items.filter((item) => {
      if (this.filter !== "all" && item.kind !== this.filter) return false;
      if (words.length === 0) return true;

      const dims =
        item.width && item.height
          ? `${item.width}x${item.height} ${item.width}×${item.height}`
          : "";
      const haystack = normalizeForSearch(
        `${item.text_preview} ${item.source_title ?? ""} ${item.ocr_text ?? ""} ${
          item.kind === "text" ? item.full_text : ""
        } ${dims}`
      );

      return words.every((word) => haystack.includes(word));
    });
  }

  getSelectedIndex(): number {
    return this.selectedIndex;
  }

  setSelectedIndex(index: number): void {
    const len = this.getFilteredItems().length;
    if (len === 0) {
      this.selectedIndex = 0;
      return;
    }
    if (index < 0) {
      this.selectedIndex = len - 1;
    } else if (index >= len) {
      this.selectedIndex = 0;
    } else {
      this.selectedIndex = index;
    }
  }

  selectById(id: number): void {
    const idx = this.getFilteredItems().findIndex((item) => item.id === id);
    if (idx !== -1) {
      this.selectedIndex = idx;
    } else {
      this.clampSelection();
    }
  }

  moveSelection(delta: number): void {
    this.setSelectedIndex(this.selectedIndex + delta);
  }

  resetSelection(): void {
    this.selectedIndex = 0;
  }

  getSelectedItem(): ClipItem | null {
    const filtered = this.getFilteredItems();
    return filtered[this.selectedIndex] ?? null;
  }

  getByShortcutNumber(num: number): ClipItem | null {
    const filtered = this.getFilteredItems();
    return filtered[num - 1] ?? null;
  }

  private clampSelection(): void {
    const len = this.getFilteredItems().length;
    if (len === 0) {
      this.selectedIndex = 0;
    } else if (this.selectedIndex >= len) {
      this.selectedIndex = len - 1;
    }
  }
}