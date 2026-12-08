import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';

/** A 16 pixel radio and its label; the label takes the color of where it is placed. */
@Component({
  selector: 'crisol-radio',
  template: `
    <label
      class="inline-flex cursor-pointer items-center gap-1.75 whitespace-nowrap"
      [class.cursor-default]="disabled()"
    >
      <span class="relative inline-grid size-4 shrink-0 place-items-center">
        <input
          type="radio"
          class="m-0 size-4 cursor-pointer appearance-none rounded-full border border-line-strong bg-surface
            transition-colors duration-100 hover:border-accent checked:border-accent checked:bg-accent
            disabled:cursor-default"
          [class.opacity-50]="disabled() && !checked()"
          [name]="name()"
          [checked]="checked()"
          [disabled]="disabled()"
          (change)="selected.emit()"
        />
        @if (checked()) {
          <span class="pointer-events-none absolute size-1.5 rounded-full bg-on-accent"></span>
        }
      </span>
      <ng-content />
    </label>
  `,
  host: { class: 'inline-flex' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Radio {
  readonly name = input.required<string>();
  readonly checked = input(false);
  readonly disabled = input(false);
  readonly selected = output();
}
