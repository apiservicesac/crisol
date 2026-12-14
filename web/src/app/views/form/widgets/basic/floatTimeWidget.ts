import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { FloatTime } from '../../../../core/format/floatTime';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-float-time-widget',
  imports: [Input],
  template: `
    <input
      crisolInput
      appearance="inline"
      type="text"
      inputmode="decimal"
      class="tabular-nums"
      [class.text-right]="display() === 'cell'"
      placeholder="00:00"
      [id]="inputId()"
      [value]="text()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [attr.aria-required]="field().required || null"
      (change)="commit(inputValue($event))"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FloatTimeWidget extends FieldWidget {
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'number' ? FloatTime.format(value) : '';
  });

  protected commit(text: string): void {
    const hours = FloatTime.parse(text);
    this.setValue(hours ?? (text.trim() === '' ? false : (this.value() ?? false)));
  }
}
