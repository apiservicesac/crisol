import { Injectable, inject } from '@angular/core';
import type { CurrencyFormat } from '../data/currencyFormat';
import { NumberFormatter } from './numberFormatter';

@Injectable({ providedIn: 'root' })
export class MonetaryFormatter {
  private static readonly defaultDecimals = 2;
  private static readonly nonBreakingSpace = String.fromCharCode(0xa0);
  private readonly numberFormatter = inject(NumberFormatter);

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
