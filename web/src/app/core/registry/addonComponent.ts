import { computed, inject, resource, type Signal, type Type } from '@angular/core';
import type { AddonDefinition } from './addonDefinition';
import { InstalledAddons } from './installedAddons';

/**
 * The component of a registry entry: at once when its chunk was loaded before, so a screen drawn again needs no
 * wait, else once the chunk has loaded. Created in an injection context (a component's field).
 */
export class AddonComponent {
  readonly component: Signal<Type<unknown> | null>;
  /** The chunk is on its way. */
  readonly loading: Signal<boolean>;

  constructor(definition: Signal<Pick<AddonDefinition, 'load'> | null>) {
    const addons = inject(InstalledAddons);
    const loaded = resource({
      params: () => definition() ?? undefined,
      loader: ({ params }) => addons.load(params),
    });
    this.component = computed(() => {
      const current = definition();
      const known = current ? addons.loadedComponent(current) : null;
      return known ?? (loaded.hasValue() ? loaded.value() : null);
    });
    this.loading = computed(() => this.component() === null && loaded.isLoading());
  }
}
