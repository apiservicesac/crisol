/** How amounts of a currency read: its symbol, on which side, and its decimals. */
export interface CurrencyFormat {
  symbol: string;
  position: 'before' | 'after';
  decimalPlaces: number;
}
