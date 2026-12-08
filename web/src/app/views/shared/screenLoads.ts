import { DestroyRef, Injectable, computed, inject, signal, type Signal } from '@angular/core';

/**
 * What the parts of a screen are still loading on their own (a widget's related records, the chatter, a kanban
 * column): provided by each screen, which shows only once they are all settled.
 */
@Injectable()
export class ScreenLoads {
  private readonly loads = signal<readonly Signal<boolean>[]>([]);

  /** Nothing drawn in the screen is loading. */
  readonly settled = computed(() => this.loads().every((loading) => !loading()));

  /** Holds the screen this part is drawn in while `loading` holds, for the life of the caller; none outside one. */
  static holdWhile(loading: Signal<boolean>): void {
    inject(ScreenLoads, { optional: true })?.hold(loading);
  }

  private hold(loading: Signal<boolean>): void {
    this.loads.update((loads) => [...loads, loading]);
    inject(DestroyRef).onDestroy(() => {
      this.loads.update((loads) => loads.filter((candidate) => candidate !== loading));
    });
  }
}
