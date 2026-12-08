import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

/** A text input; `password="True"` hides what is typed. */
@Component({
  selector: 'crisol-char-widget',
  imports: [Input],
  template: `
    <input
      crisolInput
      [type]="password() ? 'password' : 'text'"
      [appearance]="display() === 'title' ? 'title' : 'inline'"
      [id]="inputId()"
      [value]="text()"
      [placeholder]="placeholder()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [dirty]="changed()"
      [attr.aria-required]="field().required || null"
      (input)="setValue(inputValue($event))"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CharWidget extends FieldWidget {
  protected readonly password = computed(() => new ArchElementReader(this.node()).isTrue('password'));
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
}
