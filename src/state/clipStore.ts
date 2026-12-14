import type { ClipItem, ClipKind } from "../types/clipboard";

export type FilterKind = "all" | ClipKind;

const MAX_ITEMS = 20;

export class ClipStore {
  private items: ClipItem[] = [];
  private filter: FilterKind = "all";
  private searchQuery = "";
  private selectedIndex = 0;

  setItems(items: ClipItem[]): void {
    this.items = items;
    this.clampSelection();
  }

  prependItem(item: ClipItem): void {
    this.items = [
      item,
      ...this.items.filter((existing) => existing.id !== item.id),
    ].slice(0, MAX_ITEMS);
    this.selectedIndex = 0;
  }

  setFilter(filter: FilterKind): void {
    this.filter = filter;
    this.selectedIndex = 0;
  }

  setSearchQuery(query: string): void {
    this.searchQuery = query.trim().toLowerCase();
    this.selectedIndex = 0;
  }

  getSearchQuery(): string {
    return this.searchQuery;
  }

  getFilteredItems(): ClipItem[] {
    return this.items.filter((item) => {
      if (this.filter !== "all" && item.kind !== this.filter) return false;
      if (!this.searchQuery) return true;
      const target =
        item.kind === "text" ? item.full_text : item.text_preview;
      return target.toLowerCase().includes(this.searchQuery);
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