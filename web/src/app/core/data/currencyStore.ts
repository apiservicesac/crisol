import { Injectable, computed, inject, signal, untracked } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../api/recordApi';
import type { CurrencyFormat } from './currencyFormat';

@Injectable({ providedIn: 'root' })
export class CurrencyStore {
  static readonly model = 'res.currency';

  private readonly recordApi = inject(RecordApi);
  private readonly wanted = signal(false);
  private readonly currencies = injectQuery(() => ({
    ...this.recordApi.searchReadQuery(CurrencyStore.model, {
      domain: [],
      fields: ['symbol', 'position', 'decimal_places'],
      limit: 1000,
      offset: 0,
      context: { active_test: false },
    }),
    enabled: this.wanted(),
  }));
  private readonly byId = computed(
    () =>
      new Map(
        (this.currencies.data()?.records ?? []).map((record): [number, CurrencyFormat] => [
          record.id,
          {
            symbol: typeof record['symbol'] === 'string' ? record['symbol'] : '',
            position: record['position'] === 'before' ? 'before' : 'after',
            decimalPlaces: typeof record['decimal_places'] === 'number' ? record['decimal_places'] : 2,
          },
        ]),
      ),
  );

  format(currencyId: number): CurrencyFormat | null {
    if (!untracked(this.wanted)) {
      untracked(() => {
        this.wanted.set(true);
      });
    }
    return this.byId().get(currencyId) ?? null;
  }
}
