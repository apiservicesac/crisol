export class BooleanText {
  private static readonly trueTexts = new Set(['1', 'True', 'true']);
  private static readonly falseTexts = new Set(['0', 'False', 'false']);

  static isTrue(value: unknown): boolean {
    return value === true || (typeof value === 'string' && BooleanText.trueTexts.has(value));
  }

  static isFalse(value: unknown): boolean {
    return value === false || (typeof value === 'string' && BooleanText.falseTexts.has(value));
  }
}
