export class PluralKey {
  static pluralKey(key: string, count: number): string {
    return `${key}.${count === 1 ? 'one' : 'other'}`;
  }
}
