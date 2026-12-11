import { Injectable } from '@angular/core';
import type { ActionStackEntry, RecordReference } from './actionStackEntry';

@Injectable({ providedIn: 'root' })
export class ActionStack {
  of(path: string): ActionStackEntry[] {
    return [{ path, activeId: null, resId: null }];
  }

  withRecord<Entry extends ActionStackEntry>(stack: readonly Entry[], resId: RecordReference): Entry[] {
    const current = stack.at(-1);
    return current ? [...stack, { ...current, resId }] : [...stack];
  }

  withAction(stack: readonly ActionStackEntry[], path: string, activeId: number): ActionStackEntry[] {
    return [...stack, { path, activeId, resId: null }];
  }

  withOpenedAction(stack: readonly ActionStackEntry[], path: string, resId: number | null): ActionStackEntry[] {
    const opened: ActionStackEntry[] = [...stack, { path, activeId: null, resId: null }];
    return resId === null ? opened : [...opened, { path, activeId: null, resId }];
  }

  withRecordReplaced<Entry extends ActionStackEntry>(stack: readonly Entry[], resId: RecordReference): Entry[] {
    const current = stack.at(-1);
    return current ? [...stack.slice(0, -1), { ...current, resId }] : [...stack];
  }

  parent<Entry extends ActionStackEntry>(stack: readonly Entry[]): Entry[] {
    return stack.slice(0, -1);
  }

  prefixes<Entry extends ActionStackEntry>(stack: readonly Entry[]): Entry[][] {
    return stack.map((_, index) => stack.slice(0, index + 1));
  }
}
