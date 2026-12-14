/** Waits until the browser has nothing more urgent to do, so background work never delays what the user asked for. */
export class BrowserIdle {
  static readonly fallbackMilliseconds = 200;

  static wait(): Promise<void> {
    return new Promise((resolve) => {
      if ('requestIdleCallback' in window) {
        requestIdleCallback(() => {
          resolve();
        });
      } else {
        setTimeout(resolve, BrowserIdle.fallbackMilliseconds);
      }
    });
  }
}
