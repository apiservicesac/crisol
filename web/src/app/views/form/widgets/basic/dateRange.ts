import type { ArchElement } from '../../../../core/api/types/archElement';
import type { FieldValue } from '../../../../core/api/types/fieldValue';
import type { RecordValues } from '../../../../core/api/types/recordValues';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import type { RangeRole } from '../../../../design/datePicker/datePicker';

export class DateRange {
  static readonly none = new DateRange(null, null, null);

  private constructor(
    readonly role: RangeRole | null,
    readonly start: Date | null,
    readonly end: Date | null,
  ) {}

  static of(node: ArchElement, own: Date | null, values: Readonly<RecordValues>): DateRange {
    const reader = new ArchElementReader(node);
    const endField = reader.optionText('end_date_field');
    if (endField) {
      return new DateRange('start', own, DateRange.parsed(values[endField]));
    }
    const startField = reader.optionText('start_date_field');
    if (startField) {
      return new DateRange('end', DateRange.parsed(values[startField]), own);
    }
    return DateRange.none;
  }

  static parsed(value: FieldValue | undefined): Date | null {
    if (typeof value !== 'string' || value === '') {
      return null;
    }
    if (/^\d{4}-\d{2}-\d{2}$/.test(value)) {
      const [year, month, day] = value.split('-').map(Number);
      return new Date(year ?? 1970, (month ?? 1) - 1, day ?? 1);
    }
    return new Date(value);
  }
}
