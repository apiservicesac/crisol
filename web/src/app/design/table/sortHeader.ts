import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { Icon } from '../icon/icon';

export type SortDirection = 'asc' | 'desc' | null;

/**
 * A list's column header: 13 pixel grey text that turns ink under the pointer, with an arrow that shows faintly there
 * and fully once the column sorts the list (down ascending, up descending). Numbers align right.
 */
@Component({
  selector: 'th[crisol-sort-header]',
  imports: [Icon],
  template: `
    <button
      type="button"
      class="group/sort inline-flex max-w-full items-center gap-1 border-0 bg-transparent p-0 transition-colors
        duration-120 hover:text-ink"
      [class.text-ink]="direction() !== null"
      [class.flex-row-reverse]="numeric()"
      (click)="sort.emit()"
    >
      <span class="truncate">{{ label() }}</span>
      <crisol-icon
        class="transition-opacity duration-120"
        [class]="direction() !== null ? 'opacity-100' : 'opacity-0 group-hover/sort:opacity-45'"
        [name]="direction() === 'desc' ? 'arrowUp' : 'arrowDown'"
        [size]="14"
      />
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
      `h-row overflow-hidden px-2.5 text-sm font-normal whitespace-nowrap text-muted text-ellipsis select-none ` +
      (this.numeric() ? 'text-right' : 'text-left'),
  );
}
