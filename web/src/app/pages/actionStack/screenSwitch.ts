import { Injectable, computed, signal } from '@angular/core';
import type { StackScreen, StackScreenKind } from './stackScreen';

@Injectable()
export class ScreenSwitch {
  private static readonly drawnAtOnce: readonly StackScreenKind[] = ['home', 'notFound'];

  readonly shown = signal<StackScreen | null>(null);
  readonly incoming = signal<StackScreen | null>(null);
  readonly screens = computed(() => [this.shown(), this.incoming()].filter((screen) => screen !== null));
  private readonly readyKeys = signal<ReadonlySet<string>>(new Set());

  isReady(key: string): boolean {
    return this.readyKeys().has(key);
  }

  request(screen: StackScreen): void {
    if (screen.key === this.shown()?.key) {
      this.show(screen);
    } else if (ScreenSwitch.drawnAtOnce.includes(screen.kind)) {
      this.show(screen);
      this.markReady(screen.key);
    } else {
      this.forget(screen.key);
      this.incoming.set(screen);
    }
  }

  ready(key: string): void {
    if (this.screens().some((screen) => screen.key === key)) {
      this.markReady(key);
    }
    const incoming = this.incoming();
    if (incoming?.key === key) {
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
