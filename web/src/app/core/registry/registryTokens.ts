import { InjectionToken, type Provider } from '@angular/core';
import type { IconData } from './iconData';
import type { AddonDefinition } from './addonDefinition';
import type { FieldWidgetDefinition } from './fieldWidgetDefinition';
import type { SettingsWidgetDefinition } from './settingsWidgetDefinition';
import type { SystrayItemDefinition } from './systrayItemDefinition';
import type { ViewTypeDefinition } from './viewTypeDefinition';

/**
 * The extension points of the client, one multi token each. Every app (`provideViews`, `provideBase`, `provideMail`,
 * tomorrow `provideSale`) adds its own entries with these functions, so no app edits the core to add its screens.
 */
export class RegistryTokens {
  /** Field widgets, as Odoo's `registry.category("fields")`; a later entry of the same name and type wins. */
  static readonly fieldWidgets = new InjectionToken<readonly (readonly FieldWidgetDefinition[])[]>('FIELD_WIDGETS');
  static readonly viewTypes = new InjectionToken<readonly (readonly ViewTypeDefinition[])[]>('VIEW_TYPES');
  static readonly systrayItems = new InjectionToken<readonly (readonly SystrayItemDefinition[])[]>('SYSTRAY_ITEMS');
  static readonly settingsWidgets = new InjectionToken<readonly (readonly SettingsWidgetDefinition[])[]>(
    'SETTINGS_WIDGETS',
  );
  /** The icons root menus name (`icon` of GET /menus), by name; unknown names show `layout-grid`. */
  static readonly appIcons = new InjectionToken<readonly Readonly<Record<string, IconData>>[]>('APP_ICONS');
  /** What a form shows beside its sheet when the arch asks for `<chatter/>`: the last installed one. */
  static readonly formChatter = new InjectionToken<readonly (readonly AddonDefinition[])[]>('FORM_CHATTER');

  static provideFieldWidgets(definitions: readonly FieldWidgetDefinition[]): Provider {
    return { provide: RegistryTokens.fieldWidgets, useValue: definitions, multi: true };
  }

  static provideAppIcons(icons: Readonly<Record<string, IconData>>): Provider {
    return { provide: RegistryTokens.appIcons, useValue: icons, multi: true };
  }

  static provideViewTypes(definitions: readonly ViewTypeDefinition[]): Provider {
    return { provide: RegistryTokens.viewTypes, useValue: definitions, multi: true };
  }

  static provideSystrayItems(definitions: readonly SystrayItemDefinition[]): Provider {
    return { provide: RegistryTokens.systrayItems, useValue: definitions, multi: true };
  }

  static provideSettingsWidgets(definitions: readonly SettingsWidgetDefinition[]): Provider {
    return { provide: RegistryTokens.settingsWidgets, useValue: definitions, multi: true };
  }

  static provideFormChatter(definition: AddonDefinition): Provider {
    return { provide: RegistryTokens.formChatter, useValue: [definition], multi: true };
  }
}
