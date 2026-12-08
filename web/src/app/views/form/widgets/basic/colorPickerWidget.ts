import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ColorDot } from '../../../../design/colorDot/colorDot';
import { FieldWidget } from '../fieldWidget';

/** Odoo's `color_picker` of an integer color index: the color's dot, and the twelve colors to pick from. */
@Component({
  selector: 'crisol-color-picker-widget',
  imports: [ColorDot, TranslocoPipe],
  template: `
    @if (readonly()) {
      <crisol-color-dot [color]="selected()" />
    } @else {
      <div class="flex flex-wrap items-center gap-1.5" role="radiogroup" [attr.aria-label]="field().string">
        @for (color of colors; track color; let index = $index) {
          <button
            type="button"
            role="radio"
            class="grid size-6 place-items-center rounded-full"
            [class.ring-2]="color === selected()"
            [class.ring-accent]="color === selected()"
            [attr.aria-checked]="color === selected()"
            [attr.aria-label]="colorLabels[index] ?? '' | transloco"
            (click)="setValue(color)"
          >
            <crisol-color-dot [color]="color" />
          </button>
        }
      </div>
    }
  `,
  host: { class: 'flex min-h-7.5 items-center' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorPickerWidget extends FieldWidget {
  /** The names of Odoo's twelve tag colors, by index. */
  protected readonly colorLabels = [
    'colors.0',
    'colors.1',
    'colors.2',
    'colors.3',
    'colors.4',
    'colors.5',
    'colors.6',
    'colors.7',
    'colors.8',
    'colors.9',
    'colors.10',
    'colors.11',
  ];
  protected readonly colors = Array.from({ length: ColorDot.colorCount }, (_, index) => index);
  protected readonly selected = computed(() => Number(this.value() ?? 0) || 0);
}
