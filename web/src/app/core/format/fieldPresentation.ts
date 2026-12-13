import type { FieldDescription } from '../api/types/fieldDescription';
import type { ArchElement } from '../api/types/archElement';
import { ArchElementReader } from '../arch/archElementReader';

export class FieldPresentation {
  constructor(
    readonly field: FieldDescription,
    readonly widget: string | null = null,
    readonly digits: number | null = null,
    readonly currencyField: string | null = null,
  ) {}

  static of(element: ArchElement, field: FieldDescription): FieldPresentation {
    const reader = new ArchElementReader(element);
    return new FieldPresentation(
      field,
      reader.widget(),
      reader.digits() ?? field.digits?.[1] ?? null,
      reader.optionText('currency_field') ?? field.currency_field ?? null,
    );
  }
}
