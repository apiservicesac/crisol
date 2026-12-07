import type { SearchContext } from './searchContext';
import type { Domain } from './domain';

export type Many2oneValue = [number, string];

export type FieldValue = string | number | boolean | null | number[] | Many2oneValue;

export type RecordValues = Record<string, FieldValue | undefined>;

export interface ServerRecord extends RecordValues {
  id: number;
}

export interface SearchReadRequest {
  domain: Domain;
  fields: string[];
  order?: string;
  limit: number;
  offset: number;
  /** Count the total up to this many records only. */
  count_limit?: number;
  context?: SearchContext;
}

export interface SearchReadResult {
  records: ServerRecord[];
  total: number;
  /** More records match than `count_limit`: `total` is the limit. */
  total_limited: boolean;
}

export type NameSearchResult = Many2oneValue;
