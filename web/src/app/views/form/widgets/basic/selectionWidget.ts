import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { Combobox } from '../../../../design/combobox/combobox';
import type { ComboboxOption } from '../../../../design/combobox/comboboxItems';
import { Radio } from '../../../../design/radio/radio';
import { FieldWidget } from '../fieldWidget';

/**
 * A selection: the shared combobox, its label as text when read-only, or radios with `widget="radio"` (one under the
 * other, side by side with `options="{'horizontal': true}"`).
 */
@Component({
  selector: 'crisol-selection-widget',
  imports: [Combobox, Radio],
  template: `
    @if (node().attrs['widget'] === 'radio') {
      <div
        role="radiogroup"
        class="flex"
        [class]="
          horizontal()
            ? 'min-h-field flex-wrap items-center gap-x-4.5 gap-y-1.5'
            : 'flex-col items-start gap-1.5 pt-1.25 pb-1 *:min-h-5'
        "
        [attr.aria-label]="field().string"
      >
        @for (option of options(); track option.key) {
          <crisol-radio
            [name]="inputId()"
            [checked]="option.key === selected()"
            [disabled]="readonly()"
            (selected)="setValue(option.key)"
          >
            {{ option.label }}
          </crisol-radio>
        }
      </div>
    } @else if (readonly()) {
      <span class="block min-h-field py-[calc((var(--spacing-field)-1.4em)/2)] leading-[1.4] break-words">{{
        selectedLabel()
      }}</span>
    } @else {
      <crisol-combobox
        [inputId]="inputId()"
        [text]="selectedLabel()"
        [currentKey]="selected()"
        [options]="options()"
        [filterLocally]="true"
        [placeholder]="placeholder()"
        [invalid]="invalid()"
        [ariaLabel]="field().string"
        (picked)="setValue($event.key)"
      />
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectionWidget extends FieldWidget {
  protected readonly options = computed<ComboboxOption[]>(() =>
    (this.field().selection ?? []).map(([key, label]) => ({ key, label })),
  );
  protected readonly selected = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : null;
  });
  protected readonly selectedLabel = computed(
    () => this.options().find((option) => option.key === this.selected())?.label ?? '',
  );
  protected readonly horizontal = computed(() => new ArchElementReader(this.node()).optionFlag('horizontal'));
}
