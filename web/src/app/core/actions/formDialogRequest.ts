import type { ArchElement } from '../api/types/viewArch';

/** A form opened in a dialog (a window action with `target: new`): an existing record or a new one with defaults. */
export interface FormDialogRequest {
  model: string;
  resId: number | null;
  title: string;
  /** `default_<field>` entries fill the fields of a new record. */
  context: Record<string, unknown>;
  /** External identifier of the form view to show; null for the model's primary form. */
  viewXmlId: string | null;
  /** A form the arch writes inside a one2many field (Odoo's `<field><form>...</form></field>`), shown instead. */
  arch?: ArchElement | null;
  /**
   * A line of a one2many opened from its record: without buttons of its own, the dialog saves (Save & Close) or
   * discards it, and closes with the record's id when it saved.
   */
  recordDialog?: boolean;
}
