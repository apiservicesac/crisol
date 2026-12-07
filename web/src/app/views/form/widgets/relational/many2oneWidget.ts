import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { RecordAutocomplete } from './recordAutocomplete';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-many2one-widget',
  imports: [RecordAutocomplete],
  template: `
    <crisol-record-autocomplete
      [relation]="field().relation ?? ''"
      [inputId]="inputId()"
      [displayText]="displayText()"
      [placeholder]="placeholder()"
      [invalid]="invalid()"
      [dirty]="changed()"
      [clearable]="!field().required"
      (selected)="setValue($event)"
      (cleared)="setValue(false)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2oneWidget extends FieldWidget {
  protected readonly displayText = computed(() => {
    const value = this.value();
    return Array.isArray(value) && typeof value[1] === 'string' ? value[1] : '';
  });
}
