import { Injectable, computed, inject, type Type } from '@angular/core';
import type { FieldType } from '../api/types/fieldDescription';
import type { FieldWidgetDefinition } from './fieldWidgetDefinition';
import { RegistryTokens } from './registryTokens';
import { InstalledAddons } from './installedAddons';
import type { WidgetDisplay } from './widgetDisplay';

/**
 * Finds the widget of a field: the one the arch names, else the editor of its type, the most specific registration
 * (one for this display) first and, among equals, the last registered.
 */
@Injectable({ providedIn: 'root' })
export class FieldWidgetResolver {
  private readonly addons = inject(InstalledAddons);
  private readonly registered = (inject(RegistryTokens.fieldWidgets, { optional: true }) ?? []).flat().reverse();
  /** The widgets of installed modules, the last registered first. */
  private readonly definitions = computed(() => this.addons.filter(this.registered));

  /** Whether the arch's `widget` names a registered widget (it then draws read-only values itself). */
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

  /** The widget's component, loaded once. */
  load(definition: FieldWidgetDefinition): Promise<Type<unknown>> {
    return this.addons.load(definition);
  }
}
