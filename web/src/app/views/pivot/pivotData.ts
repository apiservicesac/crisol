import type { GroupCombination } from '../../core/api/types/groupCombinations';

export class PivotData {
  constructor(private readonly answers: ReadonlyMap<string, readonly GroupCombination[]>) {}

  static key(rowDepth: number, columnDepth: number): string {
    return `${rowDepth.toString()}:${columnDepth.toString()}`;
  }

  static pathKey(values: readonly unknown[]): string {
    return JSON.stringify(values);
  }

  groups(rowDepth: number, columnDepth: number): readonly GroupCombination[] {
    return this.answers.get(PivotData.key(rowDepth, columnDepth)) ?? [];
  }
}
