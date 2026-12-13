import type { ServerRecord } from './serverRecord';

export interface SearchReadResult {
  records: ServerRecord[];
  total: number;
  total_limited: boolean;
}
