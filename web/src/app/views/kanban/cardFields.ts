import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { archOption, childElements, fieldElements } from '../../core/arch/archQueries';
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

/**
 * The buttons and links of a kanban arch's `<footer>`, on every card: object buttons, `<a type="open">` (Odoo's
 * Module Info) and links to a field's URL (`<a t-att-href="record.website.raw_value">`, Learn More).
 */
export function buildCardButtons(arch: ArchElement): ArchElement[] {
  return childElements(arch)
    .filter((element) => element.tag === 'footer')
    .flatMap((footer) => childElements(footer).filter((element) => element.tag === 'button' || element.tag === 'a'));
}
