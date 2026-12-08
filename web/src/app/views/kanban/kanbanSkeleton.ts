import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Skeleton } from '../../design/skeleton/skeleton';

@Component({
  selector: 'crisol-kanban-skeleton',
  imports: [Skeleton],
  template: `
    @for (card of cards; track card) {
      <div
        class="grid min-h-28 grid-cols-[76px_minmax(0,1fr)] overflow-hidden rounded-lg border border-line bg-surface"
      >
        <crisol-skeleton class="h-full rounded-none" />
        <div class="flex flex-col gap-2 p-3">
          <crisol-skeleton class="h-4 w-3/4" />
          <crisol-skeleton class="h-3 w-1/2" />
          <crisol-skeleton class="h-3 w-2/3" />
        </div>
      </div>
    }
  `,
  host: { class: 'grid gap-2.5 sm:grid-cols-2 md:gap-3 lg:grid-cols-3 xl:grid-cols-4', 'aria-busy': 'true' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanSkeleton {
  protected readonly cards = [1, 2, 3, 4, 5, 6, 7, 8];
}
