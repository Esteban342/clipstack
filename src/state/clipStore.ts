import type { ClipItem } from "../types/clipboard";

const MAX_ITEMS = 15;

export class ClipStore {
  private items: ClipItem[] = [];
  private selectedIndex = 0;

  setItems(items: ClipItem[]): void {
    this.items = items;
    if (this.items.length === 0) {
      this.selectedIndex = 0;
    } else if (this.selectedIndex >= this.items.length) {
      this.selectedIndex = this.items.length - 1;
    }
  }

  prependItem(item: ClipItem): void {
    this.items = [
      item,
      ...this.items.filter((existing) => existing.id !== item.id),
    ].slice(0, MAX_ITEMS);
    this.selectedIndex = 0;
  }

  getItems(): ClipItem[] {
    return this.items;
  }

  getSelectedIndex(): number {
    return this.selectedIndex;
  }

  setSelectedIndex(index: number): void {
    if (this.items.length === 0) {
      this.selectedIndex = 0;
      return;
    }
    if (index < 0) {
      this.selectedIndex = this.items.length - 1;
    } else if (index >= this.items.length) {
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
    return this.items[this.selectedIndex] ?? null;
  }

  getByShortcutNumber(num: number): ClipItem | null {
    const index = num - 1;
    return this.items[index] ?? null;
  }
}