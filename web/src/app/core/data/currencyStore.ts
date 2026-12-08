import { Injectable, computed, inject, signal, untracked } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../api/recordApi';
import type { CurrencyFormat } from './currencyFormat';

/**
 * The symbol, position and decimals of every currency, read once the first amount needs them and refreshed with the
 * currencies' records.
 */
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

  /** The format of a currency; null until the currencies are read. */
  format(currencyId: number): CurrencyFormat | null {
    // Amounts are formatted inside computed values and templates, where writing a signal is an error (NG0600).
    if (!untracked(this.wanted)) {
      untracked(() => {
        this.wanted.set(true);
      });
    }
    return this.byId().get(currencyId) ?? null;
  }
}
