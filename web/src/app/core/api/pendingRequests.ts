import { Injectable, computed, signal } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class PendingRequests {
  private readonly count = signal(0);

  readonly active = computed(() => this.count() > 0);

  async track<Result>(request: () => Promise<Result>): Promise<Result> {
    this.count.update((count) => count + 1);
    try {
      return await request();
    } finally {
      this.count.update((count) => count - 1);
    }
  }
}
