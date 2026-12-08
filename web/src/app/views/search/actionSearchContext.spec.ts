import { signal } from '@angular/core';
import { ActionSearchContext } from './actionSearchContext';

describe('ActionSearchContext', () => {
  it('follows the context of the action shown', () => {
    const store = new ActionSearchContext();
    const context = signal<Record<string, unknown>>({});
    store.follow(context);
    expect(store.context()).toEqual({});
    context.set({ active_test: false });
    expect(store.context()).toEqual({ active_test: false });
  });
});
