import { ServerJson } from '../../core/api/serverJson';
import type { FieldValue } from '../../core/api/types/fieldValue';

export interface DistributionShare {
  accountIds: number[];
  percentage: number;
}

export class AnalyticDistribution {
  static readonly keySeparator = ',';
  static readonly full = 100;

  static shares(value: FieldValue | undefined): DistributionShare[] {
    if (!ServerJson.isRecordObject(value)) {
      return [];
    }
    return Object.entries(value).flatMap(([key, percentage]) => {
      const accountIds = key
        .split(AnalyticDistribution.keySeparator)
        .map(Number)
        .filter((id) => Number.isInteger(id) && id > 0);
      return accountIds.length > 0 && typeof percentage === 'number' ? [{ accountIds, percentage }] : [];
    });
  }

  static value(shares: readonly DistributionShare[]): FieldValue {
    const kept = shares.filter((share) => share.accountIds.length > 0);
    if (kept.length === 0) {
      return false;
    }
    return ServerJson.trustServerJson<FieldValue>(
      Object.fromEntries(
        kept.map((share) => [share.accountIds.join(AnalyticDistribution.keySeparator), share.percentage]),
      ),
    );
  }

  static accountIds(shares: readonly DistributionShare[]): number[] {
    return [...new Set(shares.flatMap((share) => share.accountIds))];
  }

  static total(shares: readonly DistributionShare[]): number {
    return shares.reduce((sum, share) => sum + share.percentage, 0);
  }

  static remainder(shares: readonly DistributionShare[]): number {
    return Math.max(AnalyticDistribution.full - AnalyticDistribution.total(shares), 0);
  }
}
