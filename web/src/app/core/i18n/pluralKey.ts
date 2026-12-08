export class PluralKey {
  /** Transloco has no plural rules without an extra plugin; Spanish and English only need one and other. */
  static pluralKey(key: string, count: number): string {
    return `${key}.${count === 1 ? 'one' : 'other'}`;
  }
}
