import { computed, signal } from '@angular/core';

export class ListSelection {
  readonly ids = signal<ReadonlySet<number>>(new Set());
  readonly count = computed(() => this.ids().size);

  has(id: number): boolean {
    return this.ids().has(id);
  }

  toggle(id: number, checked: boolean): void {
    this.setMany([id], checked);
  }

  setMany(ids: number[], checked: boolean): void {
    this.ids.update((current) => {
      const next = new Set(current);
      for (const id of ids) {
        if (checked) {
          next.add(id);
        } else {
          next.delete(id);
        }
      }
      return next;
    });
  }

  allSelected(ids: number[]): boolean {
    return ids.length > 0 && ids.every((id) => this.ids().has(id));
  }

  someSelected(ids: number[]): boolean {
    return ids.some((id) => this.ids().has(id));
  }

  clear(): void {
    this.ids.set(new Set());
  }
}
