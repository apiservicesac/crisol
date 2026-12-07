export type FieldType =
  | 'char'
  | 'text'
  | 'html'
  | 'boolean'
  | 'integer'
  | 'float'
  | 'monetary'
  | 'date'
  | 'datetime'
  | 'selection'
  | 'many2one'
  | 'one2many'
  | 'many2many'
  | 'json'
  | 'binary'
  | 'image';

export type SelectionOption = [string, string];

export interface FieldDescription {
  type: FieldType;
  string: string;
  help?: string;
  required?: boolean;
  readonly?: boolean;
  selection?: SelectionOption[];
  relation?: string;
  /** One2many: the many2one of the lines pointing back to the record. */
  relation_field?: string;
  /** Computed fields: what they are computed from (`parent_id.lang` follows a link) and whether they are stored. */
  depends?: string[];
  store?: boolean;
  /** An onchange method of the model watches the field (Odoo's `@api.onchange`). */
  onchange?: boolean;
}

export type FieldDescriptions = Record<string, FieldDescription | undefined>;
