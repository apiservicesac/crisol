import { computed, inject, resource, type Signal, type Type } from '@angular/core';
import type { AddonDefinition } from './addonDefinition';
import { InstalledAddons } from './installedAddons';

export class AddonComponent {
  readonly component: Signal<Type<unknown> | null>;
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
