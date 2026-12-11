export class ServerJson {
  static trustServerJson<Result>(json: unknown): Result {
    return json as Result;
  }

  static isRecordObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
  }

  static relationIds(value: unknown): number[] {
    const items: unknown[] = Array.isArray(value) ? value : [];
    return items.filter((item): item is number => typeof item === 'number');
  }
}
