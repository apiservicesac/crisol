import { afterRenderEffect, inject, untracked, type OutputEmitterRef, type Signal } from '@angular/core';
import { ScreenLoads } from './screenLoads';

export class ScreenReadiness {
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
