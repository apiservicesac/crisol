import { Injectable, computed, signal, type Signal } from '@angular/core';
import type { SearchContext } from '../../core/api/types/searchContext';

/**
 * The search context of the action a view shows, provided by the action page to everything that searches under it
 * (groups, kanban columns, the search panel): an action whose `context` sets `active_test` to false, as Odoo's
 * Currencies, shows archived records too.
 */
@Injectable()
export class ActionSearchContext {
  private readonly actionContext = signal<Signal<Record<string, unknown>>>(signal({}));

  readonly context = computed<SearchContext>(() => ActionSearchContext.fromAction(this.actionContext()()));

  static fromAction(context: Record<string, unknown>): SearchContext {
    const activeTest = context['active_test'];
    return activeTest === false || activeTest === 0 ? { active_test: false } : {};
  }

  /** Follows the context of the action shown. */
  follow(actionContext: Signal<Record<string, unknown>>): void {
    this.actionContext.set(actionContext);
  }
}
