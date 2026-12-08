import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import type { FieldValue, RecordValues } from '../api/types/recordValues';
import { CurrencyStore } from '../data/currencyStore';
import { PluralKey } from '../i18n/pluralKey';
import { FieldWidgetName } from '../registry/fieldWidgetName';
import { DateTimeFormatter } from './dateTimeFormatter';
import type { FieldPresentation } from './fieldPresentation';
import { MonetaryFormatter } from './monetaryFormatter';
import { NumberFormatter } from './numberFormatter';
import { SizeFormatter } from './sizeFormatter';

/**
 * Text of a stored value as lists, cards and read-only fields show it, by field type: numbers with the arch's
 * `digits` (2 without), amounts with their currency, dates and times in the formats of the user's language, byte
 * counts as sizes with `binary_size`. Empty values give "".
 */
@Injectable({ providedIn: 'root' })
export class FieldFormatter {
  private static readonly defaultDecimals = 2;

  private readonly transloco = inject(TranslocoService);
  private readonly numbers = inject(NumberFormatter);
  private readonly dates = inject(DateTimeFormatter);
  private readonly sizes = inject(SizeFormatter);
  private readonly amounts = inject(MonetaryFormatter);
  private readonly currencies = inject(CurrencyStore);

  /** `record` holds the currency of an amount (`currencyField` of the presentation). */
  format(value: FieldValue | undefined, presentation: FieldPresentation, record: RecordValues = {}): string {
    const field = presentation.field;
    if (presentation.widget === FieldWidgetName.BinarySize && typeof value === 'number') {
      return this.sizes.format(value);
    }
    if (field.type === 'boolean') {
      return this.transloco.translate(value ? 'common.yes' : 'common.no');
    }
    if (field.type === 'one2many' || field.type === 'many2many') {
      return this.relationCount(value);
    }
    if (value === undefined || value === null || value === false || value === '') {
      return '';
    }
    return this.text(value, presentation, record);
  }

  /**
   * A column's sum or average in a footer or group row. An amount takes the currency of the records it adds up when
   * they all share one (the symbol is left out otherwise, as sums of several currencies mean nothing).
   */
  formatAggregate(
    value: number | undefined,
    presentation: FieldPresentation,
    records: readonly RecordValues[] = [],
  ): string {
    if (value === undefined) {
      return '';
    }
    const currencyField = presentation.currencyField;
    if (presentation.field.type === 'monetary' && currencyField && records.length > 0) {
      const currencies = new Set(records.map((record) => FieldFormatter.relationId(record[currencyField])));
      const [currencyRecord] = records;
      if (currencies.size === 1 && currencyRecord) {
        return this.amount(value, presentation, currencyRecord);
      }
    }
    return presentation.field.type === 'integer'
      ? this.numbers.format(value, 0)
      : this.numbers.format(value, presentation.digits ?? FieldFormatter.defaultDecimals);
  }

  private text(value: FieldValue, presentation: FieldPresentation, record: RecordValues): string {
    switch (presentation.field.type) {
      case 'many2one':
        return Array.isArray(value) ? String(value[1]) : String(value);
      case 'binary':
        return this.transloco.translate('values.file');
      case 'image':
        return '';
      case 'selection':
        return presentation.field.selection?.find(([key]) => key === value)?.[1] ?? String(value);
      case 'integer':
        return this.numbers.format(Number(value), 0);
      case 'float':
        return this.numbers.format(Number(value), presentation.digits ?? FieldFormatter.defaultDecimals);
      case 'monetary':
        return this.amount(Number(value), presentation, record);
      case 'date':
        return this.dates.date(String(value));
      case 'datetime':
        return this.dates.dateTime(new Date(String(value)));
      default:
        return String(value);
    }
  }

  private amount(amount: number, presentation: FieldPresentation, record: RecordValues): string {
    const currencyId = presentation.currencyField
      ? FieldFormatter.relationId(record[presentation.currencyField])
      : null;
    const currency = currencyId !== null ? this.currencies.format(currencyId) : null;
    return this.amounts.format(amount, currency, presentation.digits);
  }

  /** The id of a many2one value (`[id, name]` or a bare id); null without one. */
  private static relationId(value: FieldValue | undefined): number | null {
    const id = Array.isArray(value) ? value[0] : value;
    return typeof id === 'number' ? id : null;
  }

  private relationCount(value: FieldValue | undefined): string {
    const count = Array.isArray(value) ? value.length : 0;
    return count > 0 ? this.transloco.translate(PluralKey.pluralKey('values.recordCount', count), { count }) : '';
  }
}
