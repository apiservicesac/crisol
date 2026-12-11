import type { Domain } from '../../core/api/types/domain';
import type { FieldType } from '../../core/api/types/fieldDescription';
import type { GroupBySpec } from '../../core/api/types/groupBySpec';

export interface SearchField {
  name: string;
  label: string;
  type: FieldType;
}

export interface SearchFilter {
  name: string;
  label: string;
  domain: Domain;
}

export interface SearchPanelSection {
  name: string;
  label: string;
}

export interface SearchArch {
  fields: SearchField[];
  filterGroups: SearchFilter[][];
  groupBys: GroupBySpec[];
  panelSections: SearchPanelSection[];
}
