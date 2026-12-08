import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { DateInput } from '../../../../design/datePicker/dateInput';
import { FieldWidget } from '../fieldWidget';
import { DateRange } from './dateRange';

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
      [rangeStart]="range().start"
      [rangeEnd]="range().end"
      [rangeRole]="range().role"
      (changed)="update($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DateWidget extends FieldWidget {
  protected readonly date = computed(() => DateRange.parsed(this.value()));
  protected readonly range = computed(() => DateRange.of(this.node(), this.date(), this.form.state.values()));

  protected update(date: Date | null): void {
    this.setValue(date ? DateWidget.isoDate(date) : false);
  }

  private static isoDate(date: Date): string {
    const padded = (number: number) => String(number).padStart(2, '0');
    return `${date.getFullYear()}-${padded(date.getMonth() + 1)}-${padded(date.getDate())}`;
  }
}
