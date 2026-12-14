import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { FieldFormatter } from '../../../../core/format/fieldFormatter';
import { FieldPresentation } from '../../../../core/format/fieldPresentation';
import { NumberFormatter } from '../../../../core/format/numberFormatter';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-number-widget',
  imports: [Input],
  template: `
    <input
      crisolInput
      appearance="inline"
      type="text"
      inputmode="decimal"
      class="tabular-nums"
      [class.text-right]="display() === 'cell'"
      [id]="inputId()"
      [value]="text()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      (focus)="focused.set(true)"
      (blur)="leave()"
      (input)="update($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NumberWidget extends FieldWidget {
  private static readonly defaultDecimals = 2;
  private readonly fieldFormatter = inject(FieldFormatter);
  private readonly numbers = inject(NumberFormatter);

  protected readonly focused = signal(false);
  private readonly typed = signal<string | null>(null);
  private readonly presentation = computed(() => FieldPresentation.of(this.node(), this.field()));
  protected readonly text = computed(() => {
    const typed = this.typed();
    if (typed !== null) {
      return typed;
    }
    const value = this.value();
    if (typeof value !== 'number' && typeof value !== 'string') {
      return '';
    }
    if (this.focused()) {
      const decimals =
        this.field().type === 'integer' ? 0 : (this.presentation().digits ?? NumberWidget.defaultDecimals);
      return this.numbers.format(Number(value), decimals);
    }
    return this.fieldFormatter.format(value, this.presentation(), this.form.state.values());
  });

  protected update(event: Event): void {
    const text = this.inputValue(event);
    this.typed.set(text);
    const number = this.numbers.parse(text);
    if (text.trim() === '' || number !== null) {
      this.setValue(number ?? false);
    }
  }

  protected leave(): void {
    this.focused.set(false);
    this.typed.set(null);
  }
}
