import { Injectable, computed, signal } from '@angular/core';
import type { StackScreen, StackScreenKind } from './stackScreen';

/**
 * Which screens the action stack page draws: the one shown, and the one the URL asks for while it loads out of
 * sight. The shown screen stays until the next one says it is ready, then the next one takes its place at once.
 */
@Injectable()
export class ScreenSwitch {
  /** Screens that have nothing to load. */
  private static readonly drawnAtOnce: readonly StackScreenKind[] = ['home', 'notFound'];

  readonly shown = signal<StackScreen | null>(null);
  readonly incoming = signal<StackScreen | null>(null);
  /** The shown screen first, then the one loading. */
  readonly screens = computed(() => [this.shown(), this.incoming()].filter((screen) => screen !== null));

  /** The URL asks for `screen`: it loads beside the shown one, unless it is the shown one. */
  request(screen: StackScreen): void {
    if (screen.key === this.shown()?.key || ScreenSwitch.drawnAtOnce.includes(screen.kind)) {
      this.shown.set(screen);
      this.incoming.set(null);
    } else {
      this.incoming.set(screen);
    }
  }

  /** The screen of `key` has loaded: when it is the one the URL asks for, it replaces the shown one. */
  ready(key: string): void {
    const incoming = this.incoming();
    if (incoming?.key === key) {
      this.shown.set(incoming);
      this.incoming.set(null);
    }
  }
}
