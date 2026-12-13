import type { Signal, WritableSignal } from '@angular/core';
import type { ListColumn } from './listColumn';

export class OptionalColumnChoice {
  constructor(private readonly toggled: Signal<WritableSignal<string[]>>) {}

  isShown(column: ListColumn): boolean {
    return column.optional === null || (column.optional === 'show') !== this.toggled()().includes(column.name);
  }

  shownOf(columns: readonly ListColumn[]): ListColumn[] {
    return columns.filter((column) => this.isShown(column));
  }

  toggle(columnName: string): void {
    this.toggled().update((names) =>
      names.includes(columnName) ? names.filter((name) => name !== columnName) : [...names, columnName],
    );
  }
}
