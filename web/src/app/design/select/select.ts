import { ChangeDetectionStrategy, Component, computed, input, model } from '@angular/core';
import { Icon } from '../icon/icon';

export interface SelectOption {
  value: string;
  label: string;
}

/**
 * Native select (best on phones and for screen readers) with the shared field look (`inline`: Odoo's line). Without a
 * value it shows the empty option (the placeholder, if any), never the first one; invalid, it has the danger line on a
 * pink background, as Odoo's.
 */
@Component({
  selector: 'crisol-select',
  imports: [Icon],
  template: `
    <select
      [id]="selectId()"
      [class]="selectClasses()"
      [value]="value()"
      [disabled]="disabled()"
      [attr.aria-label]="ariaLabel()"
      [attr.aria-invalid]="invalid() || null"
      (change)="choose($event)"
    >
      @if (placeholder() !== null || value() === '') {
        <option value="" [selected]="value() === ''">{{ placeholder() ?? '' }}</option>
      }
      @for (option of options(); track option.value) {
        <option [value]="option.value" [selected]="option.value === value()">{{ option.label }}</option>
      }
    </select>
    <crisol-icon name="chevronDown" [size]="14" class="pointer-events-none absolute right-2 text-muted" />
  `,
  host: { class: 'relative flex items-center' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Select {
  readonly options = input.required<SelectOption[]>();
  readonly value = model('');
  readonly selectId = input<string | null>(null);
  readonly ariaLabel = input<string | null>(null);
  readonly placeholder = input<string | null>(null);
  readonly disabled = input(false);
  readonly invalid = input(false);
  readonly inline = input(false);
  readonly dirty = input(false);

  protected choose(event: Event): void {
    if (event.target instanceof HTMLSelectElement) {
      this.value.set(event.target.value);
    }
  }

  private readonly borderClasses = computed(() => {
    if (this.invalid()) {
      return 'border-danger focus:ring-danger-soft';
    }
    return this.inline()
      ? 'border-transparent hover:border-line-strong focus:border-accent'
      : 'border-line-strong focus:border-accent focus:ring-accent-soft';
  });
  private readonly background = computed(() => {
    if (this.invalid()) {
      return 'bg-danger-soft';
    }
    if (this.dirty()) {
      return 'bg-dirty';
    }
    return this.inline() ? 'bg-transparent' : 'bg-surface';
  });

  protected readonly selectClasses = computed(() =>
    [
      'w-full appearance-none pr-7 text-base text-ink outline-none',
      'disabled:cursor-not-allowed disabled:text-muted',
      this.inline() ? 'h-8 border-0 border-b pl-0.5' : 'h-8 rounded-md border pl-2.5 focus:ring-3',
      this.borderClasses(),
      this.background(),
    ].join(' '),
  );
}
