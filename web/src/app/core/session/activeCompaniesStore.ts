import { Injectable, signal } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class ActiveCompaniesStore {
  static readonly header = 'X-Crisol-Companies';
  private static readonly storageKey = 'crisol.activeCompanies';

  private readonly chosen = signal<readonly number[]>(ActiveCompaniesStore.restore());

  readonly ids = this.chosen.asReadonly();

  choose(ids: readonly number[]): void {
    localStorage.setItem(ActiveCompaniesStore.storageKey, JSON.stringify(ids));
    this.chosen.set(ids);
  }

  headerValue(): string | null {
    const ids = this.chosen();
    return ids.length > 0 ? ids.join(',') : null;
  }

  private static restore(): readonly number[] {
    const stored = typeof localStorage === 'undefined' ? null : localStorage.getItem(ActiveCompaniesStore.storageKey);
    if (!stored) {
      return [];
    }
    const parsed: unknown = JSON.parse(stored);
    return Array.isArray(parsed) ? parsed.filter((id): id is number => typeof id === 'number') : [];
  }
}
