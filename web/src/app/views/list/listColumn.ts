import type { FieldDescription, FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { evaluateModifier } from '../../core/expressions/expressionEvaluator';
import { isNumericFieldType } from '../../core/format/fieldTypes';
import { childElements } from '../shared/archQueries';

export interface ListColumn {
  name: string;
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
}

export function buildListColumns(arch: ArchElement, fields: FieldDescriptions, model: string): ListColumn[] {
  const shown = childElements(arch).flatMap((element) => {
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
        label: element.attrs['string'] ?? field.string,
        field,
        numeric: isNumericFieldType(field.type),
        optional: optional === 'hide' || optional === 'show' ? optional : null,
        model,
        imageField: index === 0 ? imageField : null,
        widget: element.attrs['widget'] ?? null,
      };
    });
}
