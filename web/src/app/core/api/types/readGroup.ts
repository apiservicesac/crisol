import type { Domain } from './domain';
import type { FieldValue } from './recordValues';
import type { SearchContext } from './searchContext';

export interface ReadGroupRequest {
  domain: Domain;
  groupby: string;
  aggregates: string[];
  context?: SearchContext;
}

export interface RecordGroup {
  value: FieldValue;
  label: string;
  count: number;
  aggregates: Record<string, number | undefined>;
  domain: Domain;
}

export interface ReadGroupResult {
  groups: RecordGroup[];
  totals: { count: number; aggregates: Record<string, number | undefined> };
}
