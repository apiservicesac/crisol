import { Injectable, computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { MenuApi } from '../../core/api/menuApi';
import type { WindowAction } from '../../core/api/types/menuItem';
import type { ActionStackEntry } from './actionStackEntry';
import type { ResolvedStackEntry } from './resolvedStackEntry';

/** Finds the window action of each path of the URL among the actions the user may open. */
@Injectable({ providedIn: 'root' })
export class ActionResolver {
  private readonly menuApi = inject(MenuApi);
  private readonly actions = injectQuery(() => this.menuApi.actionsQuery());
  private readonly byPath = computed(
    () => new Map((this.actions.data() ?? []).map((action): [string, WindowAction] => [action.path, action])),
  );

  readonly isPending = computed(() => this.actions.isPending());

  byId(actionId: number): WindowAction | null {
    return (this.actions.data() ?? []).find((action) => action.id === actionId) ?? null;
  }

  byXmlId(xmlId: string): WindowAction | null {
    return (this.actions.data() ?? []).find((action) => action.xml_id === xmlId) ?? null;
  }

  /** The first action on a model, for the actions methods answer with a model and a record. */
  byModel(model: string): WindowAction | null {
    return (this.actions.data() ?? []).find((action) => action.model === model) ?? null;
  }

  /** The actions a model's form gear lists (Odoo's `binding_model_id`). */
  boundTo(model: string): WindowAction[] {
    return (this.actions.data() ?? []).filter((action) => action.binding_model === model);
  }

  /** The stack with its actions; null when a path names no action the user may open. */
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
