import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import type { StackScreen, StackScreenKind } from './stackScreen';

/**
 * Which screen of the action stack is shown. A screen of another app appears at once, drawing its own skeleton; within
 * the same app the previous screen stays a moment, so a quick answer swaps the screens without a flash of placeholders.
 */
@Injectable()
export class ScreenSwitch {
  static readonly patienceMilliseconds = 150;
  private static readonly drawnAtOnce: readonly StackScreenKind[] = ['home', 'notFound'];

  readonly shown = signal<StackScreen | null>(null);
  readonly incoming = signal<StackScreen | null>(null);
  readonly screens = computed(() => [this.shown(), this.incoming()].filter((screen) => screen !== null));
  private readonly readyKeys = signal<ReadonlySet<string>>(new Set());
  private revealTimer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    inject(DestroyRef).onDestroy(() => {
      clearTimeout(this.revealTimer);
    });
  }

  isReady(key: string): boolean {
    return this.readyKeys().has(key);
  }

  request(screen: StackScreen, patience = ScreenSwitch.patienceMilliseconds): void {
    clearTimeout(this.revealTimer);
    if (screen.key === this.shown()?.key) {
      this.show(screen);
    } else if (ScreenSwitch.drawnAtOnce.includes(screen.kind)) {
      this.show(screen);
      this.markReady(screen.key);
    } else if (patience === 0) {
      this.forget(screen.key);
      this.show(screen);
    } else {
      this.forget(screen.key);
      this.incoming.set(screen);
      this.revealTimer = setTimeout(() => {
        if (this.incoming()?.key === screen.key) {
          this.show(screen);
        }
      }, patience);
    }
  }

  ready(key: string): void {
    if (this.screens().some((screen) => screen.key === key)) {
      this.markReady(key);
    }
    const incoming = this.incoming();
    if (incoming?.key === key) {
      clearTimeout(this.revealTimer);
      this.show(incoming);
    }
  }

  private show(screen: StackScreen): void {
    this.shown.set(screen);
    this.incoming.set(null);
    this.readyKeys.update((keys) => new Set([...keys].filter((key) => key === screen.key)));
  }

  private forget(key: string): void {
    if (this.readyKeys().has(key)) {
      this.readyKeys.update((keys) => new Set([...keys].filter((candidate) => candidate !== key)));
    }
  }

  private markReady(key: string): void {
    if (!this.readyKeys().has(key)) {
      this.readyKeys.update((keys) => new Set([...keys, key]));
    }
  }
}
