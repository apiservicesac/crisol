import { Injectable, computed, signal } from '@angular/core';

export interface SimulatedUser {
  id: number;
  name: string;
}

@Injectable({ providedIn: 'root' })
export class SimulationStore {
  static readonly header = 'X-Crisol-Simulate-User';
  private static readonly storageKey = 'crisol.simulatedUser';

  private readonly simulated = signal<SimulatedUser | null>(SimulationStore.restore());

  readonly user = this.simulated.asReadonly();
  readonly active = computed(() => this.simulated() !== null);

  start(user: SimulatedUser): void {
    sessionStorage.setItem(SimulationStore.storageKey, JSON.stringify(user));
    this.simulated.set(user);
  }

  stop(): void {
    sessionStorage.removeItem(SimulationStore.storageKey);
    this.simulated.set(null);
  }

  private static restore(): SimulatedUser | null {
    const stored = typeof sessionStorage === 'undefined' ? null : sessionStorage.getItem(SimulationStore.storageKey);
    if (!stored) {
      return null;
    }
    const parsed: unknown = JSON.parse(stored);
    return typeof parsed === 'object' &&
      parsed !== null &&
      'id' in parsed &&
      typeof parsed.id === 'number' &&
      'name' in parsed &&
      typeof parsed.name === 'string'
      ? { id: parsed.id, name: parsed.name }
      : null;
  }
}
