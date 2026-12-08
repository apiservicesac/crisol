import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';
import { Icon } from '../icon/icon';

@Component({
  selector: 'crisol-checkbox',
  imports: [Icon],
  template: `
    <input
      type="checkbox"
      class="size-4 cursor-pointer appearance-none rounded-xs border-[1.5px] border-line-strong bg-surface
        checked:border-accent checked:bg-accent indeterminate:border-accent indeterminate:bg-accent
        disabled:cursor-not-allowed"
      [class.opacity-50]="disabled()"
      [class.cursor-default!]="readonly()"
      [id]="inputId()"
      [checked]="checked()"
      [indeterminate]="indeterminate()"
      [disabled]="disabled() || readonly()"
      [attr.aria-label]="label()"
      (click)="$event.stopPropagation()"
      (change)="toggle($event)"
    />
    @if (indeterminate()) {
      <crisol-icon name="minus" [size]="12" class="pointer-events-none absolute text-on-accent" />
    } @else if (checked()) {
      <crisol-icon name="check" [size]="12" class="pointer-events-none absolute text-on-accent" />
    }
  `,
  host: { class: 'relative inline-grid size-4 shrink-0 place-items-center align-middle' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Checkbox {
  readonly checked = model(false);
  readonly indeterminate = input(false);
  readonly disabled = input(false);
  /** Shows the value at full strength but cannot be changed (a read-only field), unlike `disabled`. */
  readonly readonly = input(false);
  readonly label = input<string | null>(null);
  readonly inputId = input<string | null>(null);

  protected toggle(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.checked.set(event.target.checked);
    }
  }
}
