import type { Domain } from '../../core/api/types/domain';

export interface GraphSeries {
  key: string;
  label: string;
  values: number[];
  domains: (Domain | null)[];
}

export interface GraphCategory {
  key: string;
  label: string;
}
