import { CdkConnectedOverlay, CdkOverlayOrigin } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, computed, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ColorDot } from '../../../../design/colorDot/colorDot';
import { ColorPalette } from '../../../../design/colorPalette/colorPalette';
import { FieldWidget } from '../fieldWidget';

/**
 * Odoo's `color_picker` of an integer color index: the color's dot, and the twelve colors to pick from, in the form's
 * row or, in a list cell, in a popover the dot opens (so the row keeps its columns).
 */
@Component({
  selector: 'crisol-color-picker-widget',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, ColorDot, ColorPalette, TranslocoPipe],
  template: `
    @if (readonly()) {
      <crisol-color-dot [color]="selected()" />
    } @else if (display() === 'cell') {
      <button
        type="button"
        cdkOverlayOrigin
        #origin="cdkOverlayOrigin"
        class="grid size-7 place-items-center rounded-sm hover:bg-hover"
        data-color-picker-toggle
        [attr.aria-label]="field().string"
        [attr.aria-expanded]="open()"
        (click)="open.set(!open())"
      >
        <crisol-color-dot [color]="selected()" [label]="'colors.' + selected() | transloco" />
      </button>
      <ng-template
        cdkConnectedOverlay
        [cdkConnectedOverlayOrigin]="origin"
        [cdkConnectedOverlayOpen]="open()"
        (overlayOutsideClick)="open.set(false)"
        (detach)="open.set(false)"
      >
        <crisol-color-palette
          class="mt-1 w-44 animate-pop-in rounded-xl border border-line bg-surface p-2 shadow-overlay"
          [selected]="selected()"
          [label]="field().string"
          (picked)="pick($event)"
        />
      </ng-template>
    } @else {
      <crisol-color-palette [selected]="selected()" [label]="field().string" (picked)="pick($event)" />
    }
  `,
  host: { class: 'flex min-h-7.5 items-center', '[class.justify-end]': "display() === 'cell'" },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorPickerWidget extends FieldWidget {
  protected readonly open = signal(false);
  protected readonly selected = computed(() => Number(this.value() ?? 0) || 0);

  protected pick(color: number): void {
    this.open.set(false);
    this.setValue(color);
  }
}
