import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { SearchText } from '../../core/format/searchText';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { SettingsApp } from './settingsArch';

export class SettingsArchReader {
  /** The `<app>` elements of a settings form, in arch order, at any depth. */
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

  /** Every text of a setting a search may find: its string, help, texts and the labels of its fields. */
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

  /** A block shows while searching when its title matches or one of its settings does. */
  static blockMatches(element: ArchElement, fields: FieldDescriptions, query: string): boolean {
    return (
      SearchText.matchesSearch(element.attrs['title'] ?? '', query) ||
      SettingsArchReader.settings(element).some((setting) => SettingsArchReader.settingMatches(setting, fields, query))
    );
  }

  /** The `<setting>` elements under an element. */
  static settings(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'setting' ? [child] : SettingsArchReader.settings(child),
    );
  }

  /** The boolean field heading a setting (Odoo puts its checkbox left of the title). */
  static headerField(element: ArchElement, fields: FieldDescriptions): ArchElement | null {
    const first = ArchElementReader.children(element).find((child) => child.tag === 'field');
    return first && fields[first.attrs['name'] ?? '']?.type === 'boolean' ? first : null;
  }

  /** The `<block>` elements under an element. */
  static blocks(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'block' ? [child] : SettingsArchReader.blocks(child),
    );
  }

  /** Whether an element holds Odoo's `res_config_dev_tool` widget (the Developer Tools block). */
  static hasDeveloperTools(element: ArchElement): boolean {
    return ArchElementReader.children(element).some(
      (child) =>
        (child.tag === 'widget' && child.attrs['name'] === 'res_config_dev_tool') ||
        SettingsArchReader.hasDeveloperTools(child),
    );
  }
}
