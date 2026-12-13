import type { FieldType } from '../../../core/api/types/fieldDescription';
import type { FieldValue } from '../../../core/api/types/fieldValue';
import type { TrackingChange } from '../api/trackingChange';

export class TrackingValue {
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
