import { signal } from '@angular/core';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { EditablePosition } from '../../../core/arch/archCapabilities';

/** The row of an editable list being edited: a record id, or `new` for the line being added. */
export type EditedRow = number | 'new';

/**
 * In-place editing of an editable list (Odoo's `editable="top"` or `"bottom"`): one row at a time. Moving to another
 * row saves the one being edited first, and stays on it when saving fails.
 */
export class ListEditing {
  readonly row = signal<EditedRow | null>(null);
  private saveRow: (() => Promise<boolean>) | null = null;

  /**
   * @param position where the new line goes
   * @param defaults values a new line starts with (the parent of a one2many line, the action's `default_<field>`)
   */
  constructor(
    readonly position: EditablePosition,
    readonly defaults: () => RecordValues = () => ({}),
  ) {}

  /** Called by the row being edited: how to save it before another row is edited. */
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

  /** Saves the edited row; resolves to whether editing ended. */
  async leave(): Promise<boolean> {
    const saveRow = this.saveRow;
    if (this.row() !== null && saveRow && !(await saveRow())) {
      return false;
    }
    this.close();
    return true;
  }

  /** Ends editing without saving. */
  close(): void {
    this.saveRow = null;
    this.row.set(null);
  }
}
