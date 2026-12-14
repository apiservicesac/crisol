import type { FieldDescriptions } from './types/fieldDescription';

export class RecordNameField {
  static readonly fallback = 'name';

  /** The field a model shows its records by: the one the server marks, or `name`. */
  static of(fields: FieldDescriptions): string {
    return Object.entries(fields).find(([, field]) => field?.rec_name === true)?.[0] ?? RecordNameField.fallback;
  }
}
