import { signal } from '@angular/core';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { EditablePosition } from '../../../core/arch/editablePosition';

export type EditedRow = number | 'new';

export class ListEditing {
  static readonly newRow = 'new' satisfies EditedRow;

  readonly row = signal<EditedRow | null>(null);
  private saveRow: (() => Promise<boolean>) | null = null;

  constructor(
    readonly position: EditablePosition,
    readonly defaults: () => RecordValues = () => ({}),
  ) {}

  register(saveRow: () => Promise<boolean>): void {
    this.saveRow = saveRow;
  }

  async edit(row: EditedRow): Promise<void> {
    if (this.row() === row) {
      return;
    }
    if (await this.leave()) {
      this.row.set(row);
    }
  }

  async leave(): Promise<boolean> {
    const saveRow = this.saveRow;
    if (this.row() !== null && saveRow && !(await saveRow())) {
      return false;
    }
    this.close();
    return true;
  }

  close(): void {
    this.saveRow = null;
    this.row.set(null);
  }
}
