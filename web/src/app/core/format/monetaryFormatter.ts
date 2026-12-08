import { Injectable, inject } from '@angular/core';
import type { CurrencyFormat } from '../data/currencyFormat';
import { NumberFormatter } from './numberFormatter';

/** An amount with its currency: the currency's decimals and symbol on its side, or a plain number without one. */
@Injectable({ providedIn: 'root' })
export class MonetaryFormatter {
  private static readonly defaultDecimals = 2;
  /** Keeps the symbol on the amount's line. */
  private static readonly nonBreakingSpace = String.fromCharCode(0xa0);
  private readonly numberFormatter = inject(NumberFormatter);

  /** `digits` (the arch's) win over the currency's decimals. */
  format(amount: number, currency: CurrencyFormat | null, digits: number | null): string {
    const decimals = digits ?? currency?.decimalPlaces ?? MonetaryFormatter.defaultDecimals;
    const number = this.numberFormatter.format(amount, decimals);
    if (!currency || number === '') {
      return number;
    }
    const space = MonetaryFormatter.nonBreakingSpace;
    return currency.position === 'before'
      ? `${currency.symbol}${space}${number}`
      : `${number}${space}${currency.symbol}`;
  }
}
