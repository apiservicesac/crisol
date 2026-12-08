import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Checkbox } from '../../../../design/checkbox/checkbox';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-boolean-widget',
  imports: [Checkbox],
  template: `
    <crisol-checkbox
      [inputId]="inputId()"
      [checked]="value() === true"
      [readonly]="readonly()"
      (checkedChange)="setValue($event)"
    />
  `,
  host: {
    '[class]':
      "display() === 'inline' ? 'mr-1.5 inline-flex h-7.5 items-center align-middle' : 'flex h-7.5 items-center'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BooleanWidget extends FieldWidget {}
