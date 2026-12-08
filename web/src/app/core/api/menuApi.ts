import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { ApiClient } from './apiClient';
import type { MenuItem, WindowAction } from './types/menuItem';

@Injectable({ providedIn: 'root' })
export class MenuApi {
  private readonly client = inject(ApiClient);
  private readonly developerMode = inject(DeveloperModeStore);

  menusQuery() {
    return queryOptions({
      queryKey: QueryKeys.menus(this.developerMode.enabled()),
      queryFn: () => this.client.get<MenuItem[]>('/menus'),
      staleTime: Infinity,
    });
  }

  actionsQuery() {
    return queryOptions({
      queryKey: QueryKeys.actions(),
      queryFn: () => this.client.get<WindowAction[]>('/actions'),
      staleTime: Infinity,
    });
  }
}
