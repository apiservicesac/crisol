import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/archElement';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { CardField } from './kanbanCard';

export class CardFields {
  static buildCardFields(arch: ArchElement, fields: FieldDescriptions): CardField[] {
    return ArchElementReader.fields(arch).flatMap((element) => {
      const name = element.attrs['name'] ?? '';
      const field = fields[name];
      return field
        ? [
            {
              name,
              field,
              widget: element.attrs['widget'] ?? null,
              invisible: element.attrs['invisible'],
              colorField: new ArchElementReader(element).optionText('color_field'),
              presentation: FieldPresentation.of(element, field),
              node: element,
            },
          ]
        : [];
    });
  }

  static buildCardButtons(arch: ArchElement): ArchElement[] {
    return ArchElementReader.children(arch)
      .filter((element) => element.tag === 'footer')
      .flatMap((footer) =>
        ArchElementReader.children(footer).filter((element) => element.tag === 'button' || element.tag === 'a'),
      );
  }
}
