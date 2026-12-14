import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

export interface SegmentedOption {
  value: string;
  label: string;
  icon?: IconName;
}

@Component({
  selector: 'crisol-segmented-control',
  imports: [Icon],
  template: `
    @for (option of options(); track option.value) {
      <button
        type="button"
        role="radio"
        class="grid h-7 place-items-center border-line-strong text-sm transition-colors duration-100 not-first:border-l"
        [class]="
          (option.icon ? 'w-[34px] ' : 'px-3 ') +
          (option.value === value()
            ? 'bg-accent-soft font-medium text-accent'
            : 'bg-surface text-muted hover:bg-sunken')
        "
        [attr.aria-checked]="option.value === value()"
        [attr.aria-label]="option.icon ? option.label : null"
        [attr.title]="option.icon ? option.label : null"
        [disabled]="disabled()"
        (click)="changed.emit(option.value)"
      >
        @if (option.icon; as icon) {
          <crisol-icon [name]="icon" [size]="14" />
        } @else {
          {{ option.label }}
        }
      </button>
    }
  `,
  host: {
    role: 'radiogroup',
    class: 'inline-flex overflow-hidden rounded-md border border-line-strong',
    '[attr.aria-label]': 'label()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SegmentedControl {
  readonly options = input.required<readonly SegmentedOption[]>();
  readonly value = input.required<string>();
  readonly label = input.required<string>();
  readonly disabled = input(false);
  readonly changed = output<string>();
}
