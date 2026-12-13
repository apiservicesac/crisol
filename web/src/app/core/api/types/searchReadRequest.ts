import type { SearchContext } from './searchContext';
import type { Domain } from './domain';

export interface SearchReadRequest {
  domain: Domain;
  fields: string[];
  order?: string;
  limit: number;
  offset: number;
  count_limit?: number;
  context?: SearchContext;
}
