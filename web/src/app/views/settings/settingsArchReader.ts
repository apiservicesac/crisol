import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/archElement';
import { SearchText } from '../../core/format/searchText';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { SettingsApp } from './settingsArch';

export class SettingsArchReader {
  static settingsApps(element: ArchElement): SettingsApp[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'app'
        ? [
            {
              name: child.attrs['name'] ?? '',
              string: child.attrs['string'] ?? child.attrs['name'] ?? '',
              logo: child.attrs['logo'] ?? null,
              element: child,
            },
          ]
        : SettingsArchReader.settingsApps(child),
    );
  }

  static settingText(element: ArchElement, fields: FieldDescriptions): string {
    const own = [element.attrs['string'], element.attrs['help'], element.attrs['title']].filter(Boolean).join(' ');
    const nested = element.children
      .map((child) => {
        if (!ArchElementReader.isElement(child)) {
          return child.text;
        }
        if (child.tag === 'field') {
          return fields[child.attrs['name'] ?? '']?.string ?? '';
        }
        return SettingsArchReader.settingText(child, fields);
      })
      .join(' ');
    return `${own} ${nested}`;
  }

  static settingMatches(element: ArchElement, fields: FieldDescriptions, query: string): boolean {
    return SearchText.matchesSearch(SettingsArchReader.settingText(element, fields), query);
  }

  static blockMatches(element: ArchElement, fields: FieldDescriptions, query: string): boolean {
    return (
      SearchText.matchesSearch(element.attrs['title'] ?? '', query) ||
      SettingsArchReader.settings(element).some((setting) => SettingsArchReader.settingMatches(setting, fields, query))
    );
  }

  static settings(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'setting' ? [child] : SettingsArchReader.settings(child),
    );
  }

  static headerField(element: ArchElement, fields: FieldDescriptions): ArchElement | null {
    const first = ArchElementReader.children(element).find((child) => child.tag === 'field');
    return first && fields[first.attrs['name'] ?? '']?.type === 'boolean' ? first : null;
  }

  static blocks(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'block' ? [child] : SettingsArchReader.blocks(child),
    );
  }

  static hasDeveloperTools(element: ArchElement): boolean {
    return ArchElementReader.children(element).some(
      (child) =>
        (child.tag === 'widget' && child.attrs['name'] === 'res_config_dev_tool') ||
        SettingsArchReader.hasDeveloperTools(child),
    );
  }
}
