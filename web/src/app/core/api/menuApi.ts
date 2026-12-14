import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { MetadataCache } from '../cache/metadataCache';
import { ApiClient } from './apiClient';
import type { MenuItem, WindowAction } from './types/menuItem';
import type { Navigation, NavigationMenu, ResolvedNavigation } from './types/navigation';

@Injectable({ providedIn: 'root' })
export class MenuApi {
  private readonly client = inject(ApiClient);
  private readonly developerMode = inject(DeveloperModeStore);
  private readonly metadataCache = inject(MetadataCache);

  navigationQuery() {
    const queryKey = QueryKeys.navigation(this.developerMode.enabled());
    return queryOptions({
      queryKey,
      queryFn: async () =>
        MenuApi.resolve(await this.metadataCache.read(queryKey, () => this.client.get<Navigation>('/navigation'))),
      staleTime: Infinity,
    });
  }

  private static resolve(navigation: Navigation): ResolvedNavigation {
    const actions = new Map(navigation.actions.map((action): [number, WindowAction] => [action.id, action]));
    const resolveMenu = (menu: NavigationMenu): MenuItem => ({
      id: menu.id,
      name: menu.name,
      sequence: menu.sequence,
      icon: menu.icon ?? null,
      color: menu.color ?? null,
      action: menu.action_id === null ? null : (actions.get(menu.action_id) ?? null),
      children: menu.children.map(resolveMenu),
    });
    return { actions: navigation.actions, menus: navigation.menus.map(resolveMenu) };
  }
}
