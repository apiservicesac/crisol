import type { FieldDescription } from '../../core/api/types/fieldDescription';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/archElement';

export interface ListColumn {
  name: string;
  node: ArchElement;
  label: string;
  field: FieldDescription;
  numeric: boolean;
  optional: 'hide' | 'show' | null;
  model: string;
  imageField: string | null;
  widget: string | null;
  colorField: string | null;
  presentation: FieldPresentation;
  aggregate: 'sum' | 'avg' | null;
  editable: boolean;
  handle: boolean;
  width: number | null;
}
