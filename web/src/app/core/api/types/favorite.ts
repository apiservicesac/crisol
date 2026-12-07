import type { Domain } from './domain';
import type { GroupBySpec } from './groupBySpec';

/** A search saved under Favorites (`ir.filters`): its domain and grouping, for some users or everyone. */
export interface Favorite {
  id: number;
  name: string;
  domain: Domain;
  groupBy: GroupBySpec | null;
  isDefault: boolean;
  shared: boolean;
}
