import { CdkConnectedOverlay, CdkOverlayOrigin, type ConnectedPosition } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import type { ListColumn } from './listColumn';

@Component({
  selector: 'crisol-optional-columns',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, Checkbox, Icon, TranslocoPipe],
  template: `
    <button
      type="button"
      cdkOverlayOrigin
      #origin="cdkOverlayOrigin"
      class="ml-auto grid size-7 place-items-center rounded-md text-ink transition-colors duration-120 hover:bg-hover"
      [attr.aria-expanded]="open()"
      [attr.aria-label]="'list.optionalColumns' | transloco"
      [attr.title]="'list.optionalColumns' | transloco"
      (click)="open.set(!open())"
    >
      <crisol-icon name="optionalColumns" [size]="16" />
    </button>
    <ng-template
      cdkConnectedOverlay
      [cdkConnectedOverlayOrigin]="origin"
      [cdkConnectedOverlayOpen]="open()"
      [cdkConnectedOverlayPositions]="positions"
      (overlayOutsideClick)="open.set(false)"
      (overlayKeydown)="closeOnEscape($event)"
      (detach)="open.set(false)"
    >
      <div
        class="mt-1 min-w-45 animate-pop-in rounded-xl border border-line bg-surface py-1.5 text-left text-base
          shadow-overlay"
      >
        <p class="px-4 pt-2 pb-1 text-xs font-medium text-subtle">{{ 'list.optionalColumns' | transloco }}</p>
        @for (column of columns(); track column.name) {
          <div class="flex min-h-8 items-center gap-2.5 px-4 py-1.25 font-normal text-ink hover:bg-hover">
            <crisol-checkbox
              [inputId]="'optional-column-' + column.name"
              [checked]="shown().includes(column.name)"
              (checkedChange)="toggled.emit(column.name)"
            />
            <label class="flex-1 cursor-pointer" [for]="'optional-column-' + column.name">{{ column.label }}</label>
          </div>
        }
      </div>
    </ng-template>
  `,
  host: { class: 'inline-flex' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class OptionalColumns {
  readonly columns = input.required<ListColumn[]>();
  readonly shown = input.required<string[]>();
  readonly toggled = output<string>();
  protected readonly open = signal(false);

  /** Under the toggle, aligned to its right edge, like Odoo's optional columns menu. */
  protected readonly positions: ConnectedPosition[] = [
    { originX: 'end', originY: 'bottom', overlayX: 'end', overlayY: 'top' },
    { originX: 'end', originY: 'top', overlayX: 'end', overlayY: 'bottom' },
  ];

  protected closeOnEscape(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      this.open.set(false);
    }
  }
}
