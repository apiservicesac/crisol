import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectIsFetching, injectIsMutating } from '@tanstack/angular-query';
import { Icon } from '../icon/icon';

/**
 * "Loading…" in the bottom right corner while the server is answering: shown only when a load lasts longer than
 * `delayMs`, so quick answers don't flicker it.
 */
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
  private readonly fetching = injectIsFetching();
  private readonly mutating = injectIsMutating();
  private readonly busy = computed(() => this.fetching() + this.mutating() > 0);
  protected readonly visible = signal(false);

  constructor() {
    let timer: ReturnType<typeof setTimeout> | undefined;
    effect(() => {
      clearTimeout(timer);
      if (this.busy()) {
        timer = setTimeout(() => {
          this.visible.set(true);
        }, LoadingIndicator.delayMs);
      } else {
        this.visible.set(false);
      }
    });
    inject(DestroyRef).onDestroy(() => {
      clearTimeout(timer);
    });
  }
}
