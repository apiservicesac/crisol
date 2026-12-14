import { InjectionToken, type Provider } from '@angular/core';
import type { IconData } from './iconData';
import type { AddonDefinition } from './addonDefinition';
import type { ClientActionDefinition } from './clientActionDefinition';
import type { FieldWidgetDefinition } from './fieldWidgetDefinition';
import type { SettingsWidgetDefinition } from './settingsWidgetDefinition';
import type { SystrayItemDefinition } from './systrayItemDefinition';
import type { ViewTypeDefinition } from './viewTypeDefinition';

export class RegistryTokens {
  static readonly fieldWidgets = new InjectionToken<readonly (readonly FieldWidgetDefinition[])[]>('FIELD_WIDGETS');
  static readonly viewTypes = new InjectionToken<readonly (readonly ViewTypeDefinition[])[]>('VIEW_TYPES');
  static readonly systrayItems = new InjectionToken<readonly (readonly SystrayItemDefinition[])[]>('SYSTRAY_ITEMS');
  static readonly settingsWidgets = new InjectionToken<readonly (readonly SettingsWidgetDefinition[])[]>(
    'SETTINGS_WIDGETS',
  );
  static readonly appIcons = new InjectionToken<readonly Readonly<Record<string, IconData>>[]>('APP_ICONS');
  static readonly formChatter = new InjectionToken<readonly (readonly AddonDefinition[])[]>('FORM_CHATTER');
  static readonly clientActions = new InjectionToken<readonly (readonly ClientActionDefinition[])[]>('CLIENT_ACTIONS');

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

  static provideClientActions(definitions: readonly ClientActionDefinition[]): Provider {
    return { provide: RegistryTokens.clientActions, useValue: definitions, multi: true };
  }
}
