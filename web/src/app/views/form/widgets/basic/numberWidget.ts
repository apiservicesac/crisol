import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

/** Integer, float and monetary. Monetary arrives as a decimal string and is sent back as a number. */
@Component({
  selector: 'crisol-number-widget',
  imports: [Input],
  template: `
    <input
      crisolInput
      appearance="inline"
      type="number"
      class="tabular-nums"
      [id]="inputId()"
      [step]="field().type === 'integer' ? 1 : 0.01"
      [value]="text()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [dirty]="changed()"
      (input)="update($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NumberWidget extends FieldWidget {
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'number' || typeof value === 'string' ? String(value) : '';
  });

  protected update(event: Event): void {
    const text = this.inputValue(event).trim();
    const number = Number(text);
    this.setValue(text === '' || Number.isNaN(number) ? false : number);
  }
}
