import { describe, expect, it } from 'vitest';
import { ServerJson } from '../../core/api/serverJson';
import type { FieldValue } from '../../core/api/types/fieldValue';
import { AnalyticDistribution } from './analyticDistribution';

const stored = (value: object): FieldValue => ServerJson.trustServerJson<FieldValue>(value);

describe('AnalyticDistribution', () => {
  it('reads accounts and percentages from the stored object', () => {
    expect(AnalyticDistribution.shares(stored({ '3': 60, '4,7': 40 }))).toEqual([
      { accountIds: [3], percentage: 60 },
      { accountIds: [4, 7], percentage: 40 },
    ]);
  });

  it('ignores empty and malformed values', () => {
    expect(AnalyticDistribution.shares(false)).toEqual([]);
    expect(AnalyticDistribution.shares(stored({ name: 10, '5': 'x' }))).toEqual([]);
  });

  it('writes shares back and clears an empty distribution', () => {
    expect(AnalyticDistribution.value([{ accountIds: [3], percentage: 100 }])).toEqual({ '3': 100 });
    expect(AnalyticDistribution.value([{ accountIds: [], percentage: 20 }])).toBe(false);
  });

  it('proposes what is left up to the whole amount', () => {
    const shares = [
      { accountIds: [3], percentage: 70 },
      { accountIds: [4], percentage: 45 },
    ];
    expect(AnalyticDistribution.total(shares)).toBe(115);
    expect(AnalyticDistribution.remainder(shares)).toBe(0);
    expect(AnalyticDistribution.remainder(shares.slice(0, 1))).toBe(30);
  });
});
