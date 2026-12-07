import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-date-widget',
  imports: [Input],
  template: `
    <input
      crisolInput
      appearance="inline"
      type="date"
      [id]="inputId()"
      [value]="text()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [dirty]="changed()"
      (input)="setValue(inputValue($event) || false)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DateWidget extends FieldWidget {
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
}
