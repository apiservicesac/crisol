import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { IconButton } from '../../design/iconButton/iconButton';

@Component({
  selector: 'crisol-pager',
  imports: [IconButton, TranslocoPipe],
  template: `
    <span class="hidden text-sm whitespace-nowrap text-muted sm:inline" aria-live="polite">{{ label() }}</span>
    <button
      crisol-icon-button
      type="button"
      icon="chevronLeft"
      [label]="'pager.previous' | transloco"
      [disabled]="!hasPrevious()"
      (click)="previous.emit()"
    ></button>
    <button
      crisol-icon-button
      type="button"
      icon="chevronRight"
      [label]="'pager.next' | transloco"
      [disabled]="!hasNext()"
      (click)="next.emit()"
    ></button>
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
