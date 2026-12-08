export class ServerJson {
  /**
   * The only type assertions of the client. The server is the contract (docs/03-api.md), so its JSON is trusted
   * to match the declared response types instead of being validated field by field.
   */
  static trustServerJson<Result>(json: unknown): Result {
    return json as Result;
  }

  static isRecordObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
  }

  /** The ids of a one2many or many2many value; anything else has none. */
  static relationIds(value: unknown): number[] {
    const items: unknown[] = Array.isArray(value) ? value : [];
    return items.filter((item): item is number => typeof item === 'number');
  }
}
