import { Injectable, computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { MenuApi } from '../api/menuApi';
import type { WindowAction } from '../api/types/menuItem';
import type { ActionStackEntry } from './actionStackEntry';
import type { ResolvedStackEntry } from './resolvedStackEntry';

@Injectable({ providedIn: 'root' })
export class ActionResolver {
  private readonly menuApi = inject(MenuApi);
  private readonly navigation = injectQuery(() => this.menuApi.navigationQuery());
  private readonly actions = computed(() => this.navigation.data()?.actions ?? []);
  private readonly byPath = computed(
    () => new Map(this.actions().map((action): [string, WindowAction] => [action.path, action])),
  );

  readonly isPending = computed(() => this.navigation.isPending());

  byId(actionId: number): WindowAction | null {
    return this.actions().find((action) => action.id === actionId) ?? null;
  }

  byXmlId(xmlId: string): WindowAction | null {
    return this.actions().find((action) => action.xml_id === xmlId) ?? null;
  }

  byModel(model: string): WindowAction | null {
    return this.actions().find((action) => action.model === model) ?? null;
  }

  boundTo(model: string): WindowAction[] {
    return this.actions().filter((action) => action.binding_model === model);
  }

  resolve(stack: readonly ActionStackEntry[]): ResolvedStackEntry[] | null {
    const resolved: ResolvedStackEntry[] = [];
    for (const entry of stack) {
      const action = this.byPath().get(entry.path);
      if (!action) {
        return null;
      }
      resolved.push({ ...entry, action });
    }
    return resolved;
  }
}
