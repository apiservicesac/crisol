import { Injectable, inject } from '@angular/core';
import type { AddonDefinition } from './addonDefinition';
import { InstalledAddons } from './installedAddons';
import { RegistryTokens } from './registryTokens';

/** Loads the code of every installed view, widget and addon while the browser is idle, so no click waits for it. */
@Injectable({ providedIn: 'root' })
export class AddonPreloader {
  static readonly parallelLoads = 2;
  static readonly idleFallbackMilliseconds = 200;
  private readonly addons = inject(InstalledAddons);
  private readonly registries: readonly (readonly (readonly AddonDefinition[])[])[] = [
    inject(RegistryTokens.viewTypes, { optional: true }) ?? [],
    inject(RegistryTokens.fieldWidgets, { optional: true }) ?? [],
    inject(RegistryTokens.formChatter, { optional: true }) ?? [],
    inject(RegistryTokens.systrayItems, { optional: true }) ?? [],
    inject(RegistryTokens.settingsWidgets, { optional: true }) ?? [],
    inject(RegistryTokens.clientActions, { optional: true }) ?? [],
  ];
  private started = false;

  preloadWhenIdle(): void {
    if (this.started) {
      return;
    }
    this.started = true;
    const queue = [
      ...new Map(this.addons.filter(this.registries.flat(2)).map((entry) => [entry.load, entry])).values(),
    ];
    for (let lane = 0; lane < AddonPreloader.parallelLoads; lane++) {
      void this.drain(queue);
    }
  }

  private async drain(queue: AddonDefinition[]): Promise<void> {
    for (let definition = queue.shift(); definition; definition = queue.shift()) {
      await AddonPreloader.idle();
      await this.addons.load(definition).catch(() => undefined);
    }
  }

  private static idle(): Promise<void> {
    return new Promise((resolve) => {
      if ('requestIdleCallback' in window) {
        requestIdleCallback(() => {
          resolve();
        });
      } else {
        setTimeout(resolve, AddonPreloader.idleFallbackMilliseconds);
      }
    });
  }
}
