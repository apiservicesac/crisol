import { signal } from '@angular/core';
import { ActionSearchContext } from './actionSearchContext';

describe('ActionSearchContext', () => {
  it('keeps active_test false from the action context, as Odoo writes it', () => {
    expect(ActionSearchContext.fromAction({ active_test: false })).toEqual({ active_test: false });
    expect(ActionSearchContext.fromAction({ active_test: true })).toEqual({});
    expect(ActionSearchContext.fromAction({ search_default_active: 1 })).toEqual({});
  });

  it('follows the context of the action shown', () => {
    const store = new ActionSearchContext();
    const context = signal<Record<string, unknown>>({});
    store.follow(context);
    expect(store.context()).toEqual({});
    context.set({ active_test: false });
    expect(store.context()).toEqual({ active_test: false });
  });
});
