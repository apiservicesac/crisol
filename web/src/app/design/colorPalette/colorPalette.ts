import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ColorDot } from '../colorDot/colorDot';

/** Odoo's twelve tag colors to pick one from, the selected one ringed. */
@Component({
  selector: 'crisol-color-palette',
  imports: [ColorDot, TranslocoPipe],
  template: `
    @for (color of colors; track color) {
      <button
        type="button"
        role="radio"
        class="grid size-6 place-items-center rounded-full"
        [class.ring-2]="color === selected()"
        [class.ring-accent]="color === selected()"
        [attr.aria-checked]="color === selected()"
        [attr.aria-label]="'colors.' + color | transloco"
        (click)="picked.emit(color)"
      >
        <crisol-color-dot [color]="color" />
      </button>
    }
  `,
  host: { class: 'flex flex-wrap items-center gap-1.5', role: 'radiogroup', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorPalette {
  protected readonly colors = Array.from({ length: ColorDot.colorCount }, (_, index) => index);
  readonly selected = input.required<number>();
  readonly label = input<string | null>(null);
  readonly picked = output<number>();
}
