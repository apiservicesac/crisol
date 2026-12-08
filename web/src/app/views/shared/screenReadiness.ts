import { afterRenderEffect, inject, untracked, type OutputEmitterRef, type Signal } from '@angular/core';
import { ScreenLoads } from './screenLoads';

/**
 * A screen tells the page it is drawn in once everything it shows has loaded, its own data and what its parts load
 * on their own (`ScreenLoads`), so the page can put it in place of the previous screen at once, complete.
 */
export class ScreenReadiness {
  /**
   * Emits `ready` whenever `complete` holds and the parts are settled, checked after each render so the parts the
   * data has just drawn are counted; runs in the constructor of a screen that provides `ScreenLoads`.
   */
  static announce(complete: Signal<boolean>, ready: OutputEmitterRef<void>): void {
    const loads = inject(ScreenLoads);
    afterRenderEffect(() => {
      if (complete() && loads.settled()) {
        untracked(() => {
          ready.emit();
        });
      }
    });
  }
}
