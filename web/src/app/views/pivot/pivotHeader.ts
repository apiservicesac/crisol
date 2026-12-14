import type { Domain } from '../../core/api/types/domain';

export interface PivotHeader {
  key: string;
  label: string;
  depth: number;
  domain: Domain;
  children: PivotHeader[];
  expanded: boolean;
  total: boolean;
}
