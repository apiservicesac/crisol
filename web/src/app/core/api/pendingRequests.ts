import { Injectable, computed, signal } from '@angular/core';

/** How many requests to the server are on their way: whatever the app sends goes through `track`. */
@Injectable({ providedIn: 'root' })
export class PendingRequests {
  private readonly count = signal(0);

  /** At least one request has not been answered yet. */
  readonly active = computed(() => this.count() > 0);

  /** Counts the request until it is answered or fails. */
  async track<Result>(request: () => Promise<Result>): Promise<Result> {
    this.count.update((count) => count + 1);
    try {
      return await request();
    } finally {
      this.count.update((count) => count - 1);
    }
  }
}
