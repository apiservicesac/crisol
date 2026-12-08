import type { FieldType } from '../api/types/fieldDescription';

export class FieldTypes {
  static isNumericFieldType(type: FieldType): boolean {
    return type === 'integer' || type === 'float' || type === 'monetary';
  }

  static isGroupableFieldType(type: FieldType): boolean {
    return ['char', 'selection', 'boolean', 'many2one', 'date', 'datetime'].includes(type);
  }

  static isTextSearchableFieldType(type: FieldType): boolean {
    return type === 'char' || type === 'text' || type === 'html';
  }
}
