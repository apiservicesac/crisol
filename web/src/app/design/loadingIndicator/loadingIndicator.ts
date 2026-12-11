import { ChangeDetectionStrategy, Component, DestroyRef, effect, inject, signal, untracked } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { PendingRequests } from '../../core/api/pendingRequests';
import { Icon } from '../icon/icon';

@Component({
  selector: 'crisol-loading-indicator',
  imports: [Icon, TranslocoPipe],
  template: `
    @if (visible()) {
      <div
        class="fixed right-4 bottom-4 z-50 flex animate-toast-in items-center gap-2 rounded-full border border-line
          bg-surface py-1.5 pr-3.5 pl-2.5 text-sm text-ink shadow-overlay"
        role="status"
      >
        <crisol-icon class="animate-spin text-accent" name="loading" [size]="16" />
        {{ 'common.loading' | transloco }}
      </div>
    }
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LoadingIndicator {
  static readonly delayMs = 400;
  static readonly lingerMs = 250;
  private readonly busy = inject(PendingRequests).active;
  protected readonly visible = signal(false);

  constructor() {
    let timer: ReturnType<typeof setTimeout> | undefined;
    effect(() => {
      const busy = this.busy();
      clearTimeout(timer);
      const visible = untracked(this.visible);
      if (busy !== visible) {
        timer = setTimeout(
          () => {
            this.visible.set(busy);
          },
          busy ? LoadingIndicator.delayMs : LoadingIndicator.lingerMs,
        );
      }
    });
    inject(DestroyRef).onDestroy(() => {
      clearTimeout(timer);
    });
  }
}
