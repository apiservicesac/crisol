import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

@Component({
  selector: 'crisol-empty-state',
  imports: [Icon],
  template: `
    <span
      class="grid size-12 place-items-center rounded-lg"
      [class]="tone() === 'danger' ? 'bg-danger-soft text-danger' : 'bg-accent-soft text-accent'"
    >
      <crisol-icon [name]="icon()" [size]="22" />
    </span>
    <p class="mt-3 text-lg font-semibold">{{ title() }}</p>
    @if (description(); as text) {
      <p class="mt-1 max-w-md text-base text-muted">{{ text }}</p>
    }
    <div class="mt-4 flex gap-2 empty:hidden"><ng-content /></div>
  `,
  host: { class: 'flex flex-col items-center px-6 py-14 text-center', role: 'status' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class EmptyState {
  readonly icon = input<IconName>('empty');
  readonly title = input.required<string>();
  readonly description = input<string | null>(null);
  readonly tone = input<'neutral' | 'danger'>('neutral');
}
