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

/** A section of the search panel (Odoo's `<searchpanel>`): the values of a field, each with its count. */
export interface SearchPanelSection {
  name: string;
  label: string;
}

/**
 * The search view, read once: text fields, filters split by separators, predefined groupings and the sections of its
 * search panel.
 */
export interface SearchArch {
  fields: SearchField[];
  filterGroups: SearchFilter[][];
  groupBys: GroupBySpec[];
  panelSections: SearchPanelSection[];
}
