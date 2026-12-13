import type { ReadGroupResult } from '../../core/api/types/readGroup';
import { CollectionState } from '../search/collectionState';

export class CollectionPager {
  static label(grouping: ReadGroupResult | null, total: number, offset: number, totalLimited: boolean): string {
    if (grouping) {
      return `1-${grouping.groups.length} / ${grouping.groups.length}`;
    }
    const first = total === 0 ? 0 : offset + 1;
    const last = offset + CollectionState.pageSize;
    return totalLimited ? `${first}-${last} / ${total}+` : `${first}-${Math.min(last, total)} / ${total}`;
  }
}
