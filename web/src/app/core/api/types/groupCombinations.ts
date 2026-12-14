import type { Domain } from './domain';
import type { FieldValue } from './fieldValue';
import type { AggregateSums } from './readGroup';
import type { SearchContext } from './searchContext';

export interface GroupCombinationsRequest {
  domain: Domain;
  groupby: string[];
  aggregates: string[];
  context?: SearchContext;
}

export interface GroupCombination {
  values: FieldValue[];
  labels: string[];
  count: number;
  aggregates: AggregateSums;
  domain: Domain;
}

export interface GroupCombinationsResult {
  groups: GroupCombination[];
}
