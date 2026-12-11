import { Injectable, computed, signal, type Signal } from '@angular/core';
import { ActionContext } from '../../core/actions/actionContext';
import type { SearchContext } from '../../core/api/types/searchContext';

@Injectable()
export class ActionSearchContext {
  private readonly actionContext = signal<Signal<Record<string, unknown>>>(signal({}));

  readonly context = computed<SearchContext>(() => new ActionContext(this.actionContext()()).searchContext());

  follow(actionContext: Signal<Record<string, unknown>>): void {
    this.actionContext.set(actionContext);
  }
}
