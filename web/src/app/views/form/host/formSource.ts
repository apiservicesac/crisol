import type { Signal } from '@angular/core';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';

export interface FormSource {
  model: Signal<string>;
  fields: Signal<FieldDescriptions>;
  arch: Signal<ArchElement | null>;
  recordId: Signal<number | null>;
  record: Signal<ServerRecord | null>;
  newRecordContext: Signal<Record<string, unknown> | null>;
  editable?: Signal<boolean>;
}
