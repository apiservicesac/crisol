import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { DateInput } from '../../../../design/datePicker/dateInput';
import { FieldWidget } from '../fieldWidget';
import { DateRange } from './dateRange';

/** Datetimes travel as RFC 3339 UTC and are edited in the browser's local time, in the language's pattern. */
@Component({
  selector: 'crisol-datetime-widget',
  imports: [DateInput],
  template: `
    <crisol-date-input
      [inputId]="inputId()"
      [value]="moment()"
      [withTime]="true"
      [readonly]="readonly()"
      [invalid]="invalid()"
      [rangeStart]="range().start"
      [rangeEnd]="range().end"
      [rangeRole]="range().role"
      (changed)="setValue($event ? $event.toISOString() : false)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DatetimeWidget extends FieldWidget {
  protected readonly moment = computed(() => DateRange.parsed(this.value()));
  protected readonly range = computed(() => DateRange.of(this.node(), this.moment(), this.form.state.values()));
}
