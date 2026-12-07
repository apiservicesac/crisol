import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Toggle } from '../../../../design/toggle/toggle';
import { FieldWidget } from '../fieldWidget';

/** Odoo's `boolean_toggle`: a switch instead of a checkbox. */
@Component({
  selector: 'crisol-boolean-toggle-widget',
  imports: [Toggle],
  template: `
    <button
      crisol-toggle
      [id]="inputId()"
      [attr.aria-label]="field().string"
      [checked]="value() === true"
      [disabled]="readonly()"
      (checkedChange)="setValue($event)"
    ></button>
  `,
  host: { class: 'flex h-7.5 items-center' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BooleanToggleWidget extends FieldWidget {}
