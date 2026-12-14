import type { Page } from '@playwright/test';

/** Holds every request of the page for a fixed time, as a distant server would, so screens show their round trips. */
export class NetworkDelay {
  static readonly roundTripMilliseconds = 500;

  constructor(private readonly page: Page) {}

  async install(): Promise<void> {
    await this.page.route('**/*', async (route) => {
      await new Promise((resolve) => setTimeout(resolve, NetworkDelay.roundTripMilliseconds));
      await route.continue();
    });
  }

  /** Holds every request until the answered function is called, as a server that has not answered yet. */
  async hold(): Promise<() => void> {
    let release: () => void = () => undefined;
    const released = new Promise<void>((resolve) => {
      release = resolve;
    });
    await this.page.route('**/*', async (route) => {
      await released;
      await route.continue();
    });
    return release;
  }

  async remove(): Promise<void> {
    await this.page.unrouteAll({ behavior: 'ignoreErrors' });
  }

  /** How many round trips, one after the other, `action` takes until the shown screen holds `selector` and has loaded. */
  async roundTrips(action: () => Promise<void>, selector: string): Promise<number> {
    const start = await this.page.evaluate(() => performance.now());
    await action();
    const handle = await this.page.waitForFunction(
      (shown) => (document.querySelector(shown) === null ? null : performance.now()),
      `[data-screen="shown"][aria-busy="false"] ${selector}`,
      { polling: 'raf', timeout: 20_000 },
    );
    const end = Number(await handle.jsonValue());
    return Math.floor((end - start) / NetworkDelay.roundTripMilliseconds);
  }
}
