import { Injectable } from '@angular/core';
import type { ActionStackEntry, RecordReference } from './actionStackEntry';

/** The moves of the breadcrumb stack: open a record of the current action, switch records, go back. */
@Injectable({ providedIn: 'root' })
export class ActionStack {
  /** A single action opened from a menu. */
  of(path: string): ActionStackEntry[] {
    return [{ path, activeId: null, resId: null }];
  }

  /** Opens a record (or a new one) from the list or kanban on top. */
  withRecord<Entry extends ActionStackEntry>(stack: readonly Entry[], resId: RecordReference): Entry[] {
    const current = stack.at(-1);
    return current ? [...stack, { ...current, resId }] : [...stack];
  }

  /** Opens another action from the record on top (its active id), as a smart button does. */
  withAction(stack: readonly ActionStackEntry[], path: string, activeId: number): ActionStackEntry[] {
    return [...stack, { path, activeId, resId: null }];
  }

  /** Opens another action (or one of its records) from the screen on top, as a button of the settings does. */
  withOpenedAction(stack: readonly ActionStackEntry[], path: string, resId: number | null): ActionStackEntry[] {
    const opened: ActionStackEntry[] = [...stack, { path, activeId: null, resId: null }];
    return resId === null ? opened : [...opened, { path, activeId: null, resId }];
  }

  /** Shows another record (or a new one) in the form on top: pager, "New", a record just created. */
  withRecordReplaced<Entry extends ActionStackEntry>(stack: readonly Entry[], resId: RecordReference): Entry[] {
    const current = stack.at(-1);
    return current ? [...stack.slice(0, -1), { ...current, resId }] : [...stack];
  }

  /** The stack of the previous breadcrumb. */
  parent<Entry extends ActionStackEntry>(stack: readonly Entry[]): Entry[] {
    return stack.slice(0, -1);
  }

  /** Every stack ending at a breadcrumb, for the links of the breadcrumbs. */
  prefixes<Entry extends ActionStackEntry>(stack: readonly Entry[]): Entry[][] {
    return stack.map((_, index) => stack.slice(0, index + 1));
  }
}
