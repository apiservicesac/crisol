import { Injectable, computed, signal } from '@angular/core';
import type { StackScreen, StackScreenKind } from './stackScreen';

@Injectable()
export class ScreenSwitch {
  private static readonly drawnAtOnce: readonly StackScreenKind[] = ['home', 'notFound'];

  readonly shown = signal<StackScreen | null>(null);
  readonly incoming = signal<StackScreen | null>(null);
  readonly screens = computed(() => [this.shown(), this.incoming()].filter((screen) => screen !== null));

  request(screen: StackScreen): void {
    if (screen.key === this.shown()?.key || ScreenSwitch.drawnAtOnce.includes(screen.kind)) {
      this.shown.set(screen);
      this.incoming.set(null);
    } else {
      this.incoming.set(screen);
    }
  }

  ready(key: string): void {
    const incoming = this.incoming();
    if (incoming?.key === key) {
      this.shown.set(incoming);
      this.incoming.set(null);
    }
  }
}
