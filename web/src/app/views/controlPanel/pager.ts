import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';

/** Odoo's pager: the range shown, then the previous and next buttons joined in one box. */
@Component({
  selector: 'crisol-pager',
  imports: [Icon, TranslocoPipe],
  template: `
    <span class="hidden text-sm whitespace-nowrap sm:inline" aria-live="polite">{{ label() }}</span>
    <div class="inline-flex overflow-hidden rounded-md border border-line-strong bg-surface" role="group">
      <button
        type="button"
        class="grid h-7.5 w-9 place-items-center hover:bg-sunken disabled:cursor-not-allowed disabled:opacity-50"
        [attr.aria-label]="'pager.previous' | transloco"
        [attr.title]="'pager.previous' | transloco"
        [disabled]="!hasPrevious()"
        (click)="previous.emit()"
      >
        <crisol-icon name="chevronLeft" />
      </button>
      <button
        type="button"
        class="grid h-7.5 w-9 place-items-center border-l border-line-strong hover:bg-sunken disabled:cursor-not-allowed disabled:opacity-50"
        [attr.aria-label]="'pager.next' | transloco"
        [attr.title]="'pager.next' | transloco"
        [disabled]="!hasNext()"
        (click)="next.emit()"
      >
        <crisol-icon name="chevronRight" />
      </button>
    </div>
  `,
  host: { class: 'flex items-center gap-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Pager {
  readonly label = input.required<string>();
  readonly hasPrevious = input(false);
  readonly hasNext = input(false);
  readonly previous = output();
  readonly next = output();
}
