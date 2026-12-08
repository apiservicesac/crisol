import type { FieldType } from '../../../core/api/types/fieldDescription';
import type { FieldValue } from '../../../core/api/types/recordValues';
import type { TrackingChange } from '../api/threadData';

export class TrackingValue {
  /**
   * A tracked value as a field of its type holds it, for the field formatter: tracking stores booleans as integers,
   * dates as the midnight of a datetime, and many2one and selection fields as their name or label.
   */
  static trackedFieldValue(value: TrackingChange['old_value'], fieldType: string): FieldValue {
    if (fieldType === 'boolean') {
      return value === 1 || value === true;
    }
    if (value === false) {
      return false;
    }
    if (fieldType === 'date' && typeof value === 'string') {
      return value.slice(0, 10);
    }
    return value;
  }

  /** The type the field formatter writes a tracked value as: names and labels are plain text. */
  static trackedFieldType(fieldType: string): FieldType {
    switch (fieldType) {
      case 'boolean':
      case 'integer':
      case 'float':
      case 'monetary':
      case 'date':
      case 'datetime':
        return fieldType;
      default:
        return 'char';
    }
  }
}
