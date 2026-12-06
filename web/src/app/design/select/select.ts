import { ChangeDetectionStrategy, Component, computed, input, model } from '@angular/core';
import { Icon } from '../icon/icon';

export interface SelectOption {
  value: string;
  label: string;
}

/** Native select (best on phones and for screen readers) with the shared field look (`inline`: Odoo's line). */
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
      @if (placeholder(); as placeholderText) {
        <option value="">{{ placeholderText }}</option>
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

  protected readonly selectClasses = computed(() =>
    [
      'w-full appearance-none pr-7 text-base text-ink outline-none focus:border-accent',
      'disabled:cursor-not-allowed disabled:text-muted',
      this.inline()
        ? 'h-8 border-0 border-b border-transparent pl-0.5 hover:border-line-strong'
        : 'h-8 rounded-md border border-line-strong pl-2.5 focus:ring-3 focus:ring-accent-soft',
      this.dirty() ? 'bg-dirty' : this.inline() ? 'bg-transparent' : 'bg-surface',
      this.invalid() ? 'border-danger' : '',
    ].join(' '),
  );
}
