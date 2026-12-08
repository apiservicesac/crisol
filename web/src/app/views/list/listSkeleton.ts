import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Skeleton } from '../../design/skeleton/skeleton';

@Component({
  selector: 'crisol-list-skeleton',
  imports: [Skeleton],
  template: `
    <div class="flex h-9.5 items-center gap-6 border-b border-line px-3.5">
      @for (column of columnSlots(); track $index) {
        <crisol-skeleton class="h-3 flex-1" />
      }
    </div>
    @for (row of rows; track row) {
      <div class="flex h-10 items-center gap-6 border-b border-line px-3.5 last:border-b-0">
        <crisol-skeleton class="size-4" />
        @for (column of columnSlots(); track $index) {
          <crisol-skeleton class="h-3.5 flex-1" />
        }
      </div>
    }
  `,
  host: { class: 'block overflow-hidden rounded-lg border border-line bg-surface', 'aria-busy': 'true' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListSkeleton {
  readonly columnCount = input(4);
  protected readonly columnSlots = computed(() => Array.from({ length: this.columnCount() }, (_, index) => index));
  protected readonly rows = [1, 2, 3, 4, 5, 6, 7, 8];
}
