import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { Icon } from '../icon/icon';

export type SortDirection = 'asc' | 'desc' | null;

@Component({
  selector: 'th[crisol-sort-header]',
  imports: [Icon],
  template: `
    <button
      type="button"
      class="inline-flex max-w-full items-center gap-1 hover:text-ink"
      [class.flex-row-reverse]="numeric()"
      (click)="sort.emit()"
    >
      <span class="truncate">{{ label() }}</span>
      @if (direction(); as current) {
        <crisol-icon [name]="current === 'asc' ? 'chevronUp' : 'chevronDown'" [size]="14" />
      }
    </button>
  `,
  host: {
    '[class]': 'classes()',
    '[attr.aria-sort]': "direction() === 'asc' ? 'ascending' : direction() === 'desc' ? 'descending' : null",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SortHeader {
  readonly label = input.required<string>();
  readonly direction = input<SortDirection>(null);
  readonly numeric = input(false);
  readonly sort = output();

  protected readonly classes = computed(
    () =>
      `h-9.5 border-b border-line px-3 text-base font-medium whitespace-nowrap text-label ` +
      (this.numeric() ? 'text-right' : 'text-left'),
  );
}
