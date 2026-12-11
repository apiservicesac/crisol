import type { Domain } from './domain';
import type { GroupBySpec } from './groupBySpec';

export interface Favorite {
  id: number;
  name: string;
  domain: Domain;
  groupBy: GroupBySpec | null;
  isDefault: boolean;
  shared: boolean;
}
