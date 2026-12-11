import { Injectable } from '@angular/core';
import { CollectionState } from './collectionState';

@Injectable({ providedIn: 'root' })
export class CollectionStateStore {
  private readonly states = new Map<number, CollectionState>();

  for(actionId: number): CollectionState {
    let state = this.states.get(actionId);
    if (!state) {
      state = new CollectionState();
      this.states.set(actionId, state);
    }
    return state;
  }

  peek(actionId: number): CollectionState | null {
    return this.states.get(actionId) ?? null;
  }
}
