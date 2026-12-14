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
  relation_field?: string;
  depends?: string[];
  store?: boolean;
  onchange?: boolean;
  digits?: [number, number];
  currency_field?: string;
  /** True on the field the model shows records by. */
  rec_name?: boolean;
}

export type FieldDescriptions = Record<string, FieldDescription | undefined>;
