import type { FieldDescription } from '../../core/api/types/fieldDescription';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/viewArch';

export interface ListColumn {
  name: string;
  /** The `<field>` of the arch, rendered by the field's widget when the row is edited in place. */
  node: ArchElement;
  label: string;
  field: FieldDescription;
  numeric: boolean;
  /** `optional="hide"` or `"show"`: the user can toggle it; null: always shown. */
  optional: 'hide' | 'show' | null;
  /** Model of the records, for the image URLs of `imageField`. */
  model: string;
  /** An image field of the arch shown as the avatar of this (first) column instead of a column of its own. */
  imageField: string | null;
  /** The arch's `widget` (`many2one_avatar`, `boolean_toggle`, `badge`...), null without one. */
  widget: string | null;
  /** `options="{'color_field': 'color'}"` of `many2many_tags`: the related field holding each tag's color. */
  colorField: string | null;
  /** How its values read: the widget, `digits` and an amount's currency field. */
  presentation: FieldPresentation;
  /** Odoo's `sum="..."` or `avg="..."` on a numeric column: the footer and group rows show it; null shows nothing. */
  aggregate: 'sum' | 'avg' | null;
  /** The list is editable (`editable="top"` or `"bottom"`) and so is the field: its value changes in place. */
  editable: boolean;
}
