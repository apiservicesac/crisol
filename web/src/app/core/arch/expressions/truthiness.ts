export class Truthiness {
  /** Python truthiness: false, null, 0, "" and [] are false. */
  static isTruthy(value: unknown): boolean {
    return Array.isArray(value) ? value.length > 0 : Boolean(value);
  }
}
