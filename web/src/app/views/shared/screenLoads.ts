import { DestroyRef, Injectable, computed, inject, signal, type Signal } from '@angular/core';

@Injectable()
export class ScreenLoads {
  private readonly loads = signal<readonly Signal<boolean>[]>([]);

  readonly settled = computed(() => this.loads().every((loading) => !loading()));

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
