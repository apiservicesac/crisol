import type { FieldDescription } from '../api/types/fieldDescription';
import type { ArchElement } from '../api/types/viewArch';
import { ArchElementReader } from '../arch/archElementReader';

/**
 * How a field shows wherever it is drawn (list cell, mobile row, kanban card, read-only form field), read once from
 * its arch element: the widget, the decimals and the `currency_field` of an amount. The field's own `digits` and
 * `currency_field` apply unless the arch overrides them, as in Odoo.
 */
export class FieldPresentation {
  constructor(
    readonly field: FieldDescription,
    readonly widget: string | null = null,
    readonly digits: number | null = null,
    /** The field of the record holding an amount's currency (`options="{'currency_field': 'currency_id'}"`). */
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
