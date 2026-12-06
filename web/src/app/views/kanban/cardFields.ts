import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { archOption, fieldElements } from '../shared/archQueries';
import type { CardField } from './kanbanCard';

/** The fields a kanban arch shows on its cards, with their widget, `invisible` and tag color field. */
export function buildCardFields(arch: ArchElement, fields: FieldDescriptions): CardField[] {
  return fieldElements(arch).flatMap((element) => {
    const name = element.attrs['name'] ?? '';
    const field = fields[name];
    return field
      ? [
          {
            name,
            field,
            widget: element.attrs['widget'] ?? null,
            invisible: element.attrs['invisible'],
            colorField: archOption(element, 'color_field') ?? null,
          },
        ]
      : [];
  });
}
