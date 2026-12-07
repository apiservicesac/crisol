import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { Radio } from '../../../../design/radio/radio';
import { Select } from '../../../../design/select/select';
import { FieldWidget } from '../fieldWidget';

/** A select, or radios with `widget="radio"`. */
@Component({
  selector: 'crisol-selection-widget',
  imports: [Radio, Select],
  template: `
    @if (node().attrs['widget'] === 'radio') {
      <div class="flex min-h-7.5 flex-wrap items-center gap-x-4" role="radiogroup">
        @for (option of options(); track option.value) {
          <crisol-radio
            [name]="inputId()"
            [checked]="option.value === selected()"
            [disabled]="readonly()"
            (selected)="choose(option.value)"
          >
            {{ option.label }}
          </crisol-radio>
        }
      </div>
    } @else {
      <crisol-select
        [selectId]="inputId()"
        [inline]="true"
        [options]="options()"
        [placeholder]="''"
        [value]="selected()"
        [disabled]="readonly()"
        [invalid]="invalid()"
        [dirty]="changed()"
        (valueChange)="choose($event)"
      />
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectionWidget extends FieldWidget {
  protected readonly options = computed(() =>
    (this.field().selection ?? []).map(([value, label]) => ({ value, label })),
  );
  protected readonly selected = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });

  protected choose(value: string): void {
    this.setValue(value === '' ? false : value);
  }
}
