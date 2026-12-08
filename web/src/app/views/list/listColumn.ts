import type { FieldDescription, FieldDescriptions } from '../../core/api/types/fieldDescription';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/viewArch';
import { evaluateModifier } from '../../core/arch/expressions/expressionEvaluator';
import { isNumericFieldType } from '../../core/format/fieldTypes';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { ArchElementReader } from '../../core/arch/archElementReader';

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

export function buildListColumns(arch: ArchElement, fields: FieldDescriptions, model: string): ListColumn[] {
  const capabilities = ArchCapabilities.of(arch);
  const editableList = capabilities.editable !== null && capabilities.edit;
  const shown = ArchElementReader.children(arch).flatMap((element) => {
    const name = element.attrs['name'];
    const field = name ? fields[name] : undefined;
    if (element.tag !== 'field' || !name || !field || evaluateModifier(element.attrs['column_invisible'], {})) {
      return [];
    }
    return [{ element, name, field }];
  });
  const imageField = shown.find((entry) => entry.field.type === 'image')?.name ?? null;
  return shown
    .filter((entry) => entry.field.type !== 'image')
    .map(({ element, name, field }, index) => {
      const optional = element.attrs['optional'];
      return {
        name,
        node: element,
        label: element.attrs['string'] ?? field.string,
        field,
        numeric: isNumericFieldType(field.type),
        optional: optional === 'hide' || optional === 'show' ? optional : null,
        model,
        imageField: index === 0 ? imageField : null,
        widget: element.attrs['widget'] ?? null,
        colorField: new ArchElementReader(element).optionText('color_field'),
        presentation: FieldPresentation.of(element, field),
        aggregate: listAggregate(element, field),
        editable: editableList && !field.readonly && !evaluateModifier(element.attrs['readonly'], {}),
      };
    });
}

function listAggregate(element: ArchElement, field: FieldDescription): 'sum' | 'avg' | null {
  if (!isNumericFieldType(field.type)) {
    return null;
  }
  return element.attrs['sum'] !== undefined ? 'sum' : element.attrs['avg'] !== undefined ? 'avg' : null;
}

/** The value a column's footer or group row shows: its sum, or the average over the records counted. */
export function aggregatedValue(column: ListColumn, sum: number | undefined, count: number): number | undefined {
  if (column.aggregate === null || sum === undefined) {
    return undefined;
  }
  return column.aggregate === 'avg' ? (count > 0 ? sum / count : 0) : sum;
}
