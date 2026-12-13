import { ServerJson } from '../../core/api/serverJson';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/archElement';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { SearchArch } from './searchArch';

export class SearchArchParser {
  static parseSearchArch(arch: ArchElement | undefined, fields: FieldDescriptions): SearchArch {
    const result: SearchArch = { fields: [], filterGroups: [[]], groupBys: [], panelSections: [] };
    for (const element of arch ? ArchElementReader.children(arch) : []) {
      SearchArchParser.readElement(element, fields, result);
    }
    result.filterGroups = result.filterGroups.filter((group) => group.length > 0);
    return result;
  }

  private static readElement(element: ArchElement, fields: FieldDescriptions, result: SearchArch): void {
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
        for (const child of ArchElementReader.children(element)) {
          const fieldName = child.attrs['name'] ?? '';
          const field = fields[fieldName];
          if (child.tag === 'field' && field) {
            result.panelSections.push({ name: fieldName, label: child.attrs['string'] ?? field.string });
          }
        }
        break;
      case 'group':
        for (const child of ArchElementReader.children(element)) {
          SearchArchParser.readElement(child, fields, result);
        }
        break;
      case 'filter': {
        const label = element.attrs['string'] ?? name;
        const groupBy = element.attrs['group_by'];
        const domain = SearchArchParser.parseDomain(element.attrs['domain']);
        if (groupBy) {
          result.groupBys.push({ groupBy, label, name });
        } else if (domain) {
          result.filterGroups.at(-1)?.push({ name, label, domain });
        }
        break;
      }
    }
  }

  private static parseDomain(source: string | undefined): Domain | null {
    if (!source) {
      return null;
    }
    try {
      const json: unknown = JSON.parse(source);
      return Array.isArray(json) && !json.some((term) => ServerJson.isRecordObject(term))
        ? ServerJson.trustServerJson<Domain>(json)
        : null;
    } catch {
      return null;
    }
  }
}
