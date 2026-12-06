import { isRecordObject, trustServerJson } from '../../core/api/narrow';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions, FieldType } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { childElements } from '../shared/archQueries';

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

export interface GroupBySpec {
  /** Field name, with an optional date granularity: `create_date:month`. */
  groupBy: string;
  label: string;
  /** The `name` of the arch's filter, for `search_default_<name>`; absent for custom groupings. */
  name?: string;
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

export function parseSearchArch(arch: ArchElement | undefined, fields: FieldDescriptions): SearchArch {
  const result: SearchArch = { fields: [], filterGroups: [[]], groupBys: [], panelSections: [] };
  for (const element of arch ? childElements(arch) : []) {
    readElement(element, fields, result);
  }
  result.filterGroups = result.filterGroups.filter((group) => group.length > 0);
  return result;
}

function readElement(element: ArchElement, fields: FieldDescriptions, result: SearchArch): void {
  const name = element.attrs['name'] ?? '';
  switch (element.tag) {
    case 'field': {
      const field = fields[name];
      if (field) {
        result.fields.push({ name, label: element.attrs['string'] ?? field.string, type: field.type });
      }
      break;
    }
    case 'separator':
      result.filterGroups.push([]);
      break;
    case 'searchpanel':
      for (const child of childElements(element)) {
        const fieldName = child.attrs['name'] ?? '';
        const field = fields[fieldName];
        if (child.tag === 'field' && field) {
          result.panelSections.push({ name: fieldName, label: child.attrs['string'] ?? field.string });
        }
      }
      break;
    case 'group':
      for (const child of childElements(element)) {
        readElement(child, fields, result);
      }
      break;
    case 'filter': {
      const label = element.attrs['string'] ?? name;
      const groupBy = element.attrs['group_by'];
      const domain = parseDomain(element.attrs['domain']);
      if (groupBy) {
        result.groupBys.push({ groupBy, label, name });
      } else if (domain) {
        result.filterGroups.at(-1)?.push({ name, label, domain });
      }
      break;
    }
  }
}

function parseDomain(source: string | undefined): Domain | null {
  if (!source) {
    return null;
  }
  try {
    const json: unknown = JSON.parse(source);
    return Array.isArray(json) && !json.some((term) => isRecordObject(term)) ? trustServerJson<Domain>(json) : null;
  } catch {
    return null;
  }
}
