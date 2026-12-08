import { Injectable, computed, inject, type Type } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { SessionApi } from '../api/sessionApi';
import type { AddonDefinition } from './addonDefinition';

/**
 * Which registry entries apply: those of the modules installed on the server (`modules` of the session), and their
 * components, each loaded once.
 */
@Injectable({ providedIn: 'root' })
export class InstalledAddons {
  private readonly sessionApi = inject(SessionApi);
  // Reads the session the guard loads; it never fetches it itself.
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));
  private readonly loaded = new Map<AddonDefinition['load'], Promise<Type<unknown>>>();
  private readonly components = new Map<AddonDefinition['load'], Type<unknown>>();

  readonly modules = computed(() => new Set(this.session.data()?.modules ?? []));

  isInstalled(module: string | undefined): boolean {
    return module === undefined || this.modules().has(module);
  }

  /** The entries of installed modules; read in a `computed`, it follows the session. */
  filter<Definition extends { module?: string }>(definitions: readonly Definition[]): Definition[] {
    return definitions.filter((definition) => this.isInstalled(definition.module));
  }

  load(definition: Pick<AddonDefinition, 'load'>): Promise<Type<unknown>> {
    let component = this.loaded.get(definition.load);
    if (!component) {
      component = definition.load().then((loaded) => {
        this.components.set(definition.load, loaded);
        return loaded;
      });
      this.loaded.set(definition.load, component);
    }
    return component;
  }

  /** The component of an entry loaded before, at once, so a screen drawn again needs no wait; null otherwise. */
  loadedComponent(definition: Pick<AddonDefinition, 'load'>): Type<unknown> | null {
    return this.components.get(definition.load) ?? null;
  }
}
