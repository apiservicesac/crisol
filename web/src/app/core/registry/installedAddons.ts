import { Injectable, computed, inject, type Type } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { SessionApi } from '../api/sessionApi';
import type { AddonDefinition } from './addonDefinition';

@Injectable({ providedIn: 'root' })
export class InstalledAddons {
  private readonly sessionApi = inject(SessionApi);
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));
  private readonly loaded = new Map<AddonDefinition['load'], Promise<Type<unknown>>>();
  private readonly components = new Map<AddonDefinition['load'], Type<unknown>>();

  readonly modules = computed(() => new Set(this.session.data()?.modules ?? []));

  isInstalled(module: string | undefined): boolean {
    return module === undefined || this.modules().has(module);
  }

  filter<Definition extends { module?: string }>(definitions: readonly Definition[]): Definition[] {
    return definitions.filter((definition) => this.isInstalled(definition.module));
  }

  load(definition: Pick<AddonDefinition, 'load'>): Promise<Type<unknown>> {
    let component = this.loaded.get(definition.load);
    if (!component) {
      component = definition.load().then(
        (loaded) => {
          this.components.set(definition.load, loaded);
          return loaded;
        },
        (error: unknown) => {
          this.loaded.delete(definition.load);
          throw error;
        },
      );
      this.loaded.set(definition.load, component);
    }
    return component;
  }

  loadedComponent(definition: Pick<AddonDefinition, 'load'>): Type<unknown> | null {
    return this.components.get(definition.load) ?? null;
  }
}
