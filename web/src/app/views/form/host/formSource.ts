import type { Signal } from '@angular/core';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';

/** What a form host shows, which `FormSync` keeps in its `FormContext`. */
export interface FormSource {
  model: Signal<string>;
  fields: Signal<FieldDescriptions>;
  arch: Signal<ArchElement | null>;
  /** The record shown; null for a new one. */
  recordId: Signal<number | null>;
  record: Signal<ServerRecord | null>;
  /** Once the form can start a new record: the context whose `default_<field>` values it gets; null otherwise. */
  newRecordContext: Signal<Record<string, unknown> | null>;
  /** Odoo's `edit="0"`: false shows every field read-only. */
  editable?: Signal<boolean>;
}
