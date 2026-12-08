import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { DateInput } from '../../../../design/datePicker/dateInput';
import { FieldWidget } from '../fieldWidget';

/** A date (`2026-12-07`) in the language's pattern, with the date picker. */
@Component({
  selector: 'crisol-date-widget',
  imports: [DateInput],
  template: `
    <crisol-date-input
      [inputId]="inputId()"
      [value]="date()"
      [readonly]="readonly()"
      [invalid]="invalid()"
      (changed)="update($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DateWidget extends FieldWidget {
  protected readonly date = computed(() => {
    const value = this.value();
    if (typeof value !== 'string' || value === '') {
      return null;
    }
    const [year, month, day] = value.split('-').map(Number);
    return new Date(year ?? 1970, (month ?? 1) - 1, day ?? 1);
  });

  protected update(date: Date | null): void {
    this.setValue(date ? DateWidget.isoDate(date) : false);
  }

  private static isoDate(date: Date): string {
    const padded = (number: number) => String(number).padStart(2, '0');
    return `${date.getFullYear()}-${padded(date.getMonth() + 1)}-${padded(date.getDate())}`;
  }
}
