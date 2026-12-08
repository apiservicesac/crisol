import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Skeleton } from '../../design/skeleton/skeleton';

@Component({
  selector: 'crisol-form-skeleton',
  imports: [Skeleton],
  template: `
    <div class="mb-5 grid grid-cols-[56px_minmax(0,1fr)] gap-3 md:grid-cols-[88px_minmax(0,1fr)] md:gap-4.5">
      <crisol-skeleton class="size-14 rounded-lg md:size-22" />
      <crisol-skeleton class="h-8 w-2/3 self-center" />
    </div>
    <div class="grid gap-x-9 gap-y-3 md:grid-cols-2">
      @for (row of rows; track row) {
        <div class="flex items-center gap-4">
          <crisol-skeleton class="h-3.5 w-28" /><crisol-skeleton class="h-3.5 flex-1" />
        </div>
      }
    </div>
  `,
  host: { class: 'block', 'aria-busy': 'true' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormSkeleton {
  protected readonly rows = [1, 2, 3, 4, 5, 6, 7, 8];
}
