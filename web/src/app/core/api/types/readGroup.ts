import type { Domain } from './domain';
import type { FieldValue } from './recordValues';
import type { SearchContext } from './searchContext';

export interface ReadGroupRequest {
  domain: Domain;
  groupby: string;
  aggregates: string[];
  context?: SearchContext;
}

export type AggregateSums = Record<string, number | string | undefined>;

export interface RecordGroup {
  value: FieldValue;
  label: string;
  count: number;
  aggregates: AggregateSums;
  domain: Domain;
}

export interface ReadGroupResult {
  groups: RecordGroup[];
  totals: { count: number; aggregates: AggregateSums };
}
