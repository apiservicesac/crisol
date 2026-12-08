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
      component = definition.load();
      this.loaded.set(definition.load, component);
    }
    return component;
  }
}
