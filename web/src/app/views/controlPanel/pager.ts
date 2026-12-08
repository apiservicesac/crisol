import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ButtonGroup } from '../../design/buttonGroup/buttonGroup';
import { Icon } from '../../design/icon/icon';

/** The pager: the range shown in grey, then the previous and next buttons joined in one box. */
@Component({
  selector: 'crisol-pager',
  imports: [ButtonGroup, Icon, TranslocoPipe],
  template: `
    <span
      class="hidden rounded-sm px-1 py-0.5 text-sm whitespace-nowrap text-muted tabular-nums sm:inline"
      aria-live="polite"
      >{{ label() }}</span
    >
    <crisol-button-group>
      <button
        type="button"
        [attr.aria-label]="'pager.previous' | transloco"
        [attr.title]="'pager.previous' | transloco"
        [disabled]="!hasPrevious()"
        (click)="previous.emit()"
      >
        <crisol-icon name="chevronLeft" />
      </button>
      <button
        type="button"
        [attr.aria-label]="'pager.next' | transloco"
        [attr.title]="'pager.next' | transloco"
        [disabled]="!hasNext()"
        (click)="next.emit()"
      >
        <crisol-icon name="chevronRight" />
      </button>
    </crisol-button-group>
  `,
  host: { class: 'flex items-center gap-2.5' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Pager {
  readonly label = input.required<string>();
  readonly hasPrevious = input(false);
  readonly hasNext = input(false);
  readonly previous = output();
  readonly next = output();
}
