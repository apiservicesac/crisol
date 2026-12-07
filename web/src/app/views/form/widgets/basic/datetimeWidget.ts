import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

/** Datetimes travel as RFC 3339 UTC and are edited in the browser's local time. */
@Component({
  selector: 'crisol-datetime-widget',
  imports: [Input],
  template: `
    <input
      crisolInput
      appearance="inline"
      type="datetime-local"
      [id]="inputId()"
      [value]="localText()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [dirty]="changed()"
      (input)="update($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DatetimeWidget extends FieldWidget {
  protected readonly localText = computed(() => {
    const value = this.value();
    if (typeof value !== 'string' || value === '') {
      return '';
    }
    const date = new Date(value);
    const local = new Date(date.getTime() - date.getTimezoneOffset() * 60_000);
    return local.toISOString().slice(0, 16);
  });

  protected update(event: Event): void {
    const text = this.inputValue(event);
    this.setValue(text === '' ? false : new Date(text).toISOString());
  }
}
