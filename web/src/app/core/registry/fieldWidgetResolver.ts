import { Injectable, computed, inject } from '@angular/core';
import type { FieldType } from '../api/types/fieldDescription';
import type { FieldWidgetDefinition } from './fieldWidgetDefinition';
import { RegistryTokens } from './registryTokens';
import { InstalledAddons } from './installedAddons';
import type { WidgetDisplay } from './widgetDisplay';

@Injectable({ providedIn: 'root' })
export class FieldWidgetResolver {
  private readonly addons = inject(InstalledAddons);
  private readonly registered = (inject(RegistryTokens.fieldWidgets, { optional: true }) ?? []).flat().reverse();
  private readonly definitions = computed(() => this.addons.filter(this.registered));

  isNamed(widgetName: string | null | undefined): boolean {
    return widgetName ? this.definitions().some((definition) => definition.name === widgetName) : false;
  }

  find(
    fieldType: FieldType,
    widgetName: string | null | undefined,
    display: WidgetDisplay,
  ): FieldWidgetDefinition | null {
    const candidates = this.definitions().filter(
      (definition) =>
        (definition.fieldTypes === undefined || definition.fieldTypes.includes(fieldType)) &&
        (definition.displays === undefined || definition.displays.includes(display)),
    );
    const named = widgetName ? candidates.filter((definition) => definition.name === widgetName) : [];
    const pool = named.length > 0 ? named : candidates.filter((definition) => definition.name === undefined);
    return pool.find((definition) => definition.displays !== undefined) ?? pool[0] ?? null;
  }
}
