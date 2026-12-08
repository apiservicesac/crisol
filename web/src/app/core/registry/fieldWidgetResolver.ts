import { Injectable, inject, type Type } from '@angular/core';
import type { FieldType } from '../api/types/fieldDescription';
import type { FieldWidgetDefinition } from './fieldWidgetDefinition';
import { FIELD_WIDGETS } from './fieldWidgets';
import type { WidgetDisplay } from './widgetDisplay';

/**
 * Finds the widget of a field: the one the arch names, else the editor of its type, the most specific registration
 * (one for this display) first and, among equals, the last registered.
 */
@Injectable({ providedIn: 'root' })
export class FieldWidgetResolver {
  private readonly definitions = (inject(FIELD_WIDGETS, { optional: true }) ?? []).flat().reverse();
  private readonly loaded = new Map<FieldWidgetDefinition, Promise<Type<unknown>>>();

  /** Whether the arch's `widget` names a registered widget (it then draws read-only values itself). */
  isNamed(widgetName: string | null | undefined): boolean {
    return widgetName ? this.definitions.some((definition) => definition.name === widgetName) : false;
  }

  find(
    fieldType: FieldType,
    widgetName: string | null | undefined,
    display: WidgetDisplay,
  ): FieldWidgetDefinition | null {
    const candidates = this.definitions.filter(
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
    let component = this.loaded.get(definition);
    if (!component) {
      component = definition.load();
      this.loaded.set(definition, component);
    }
    return component;
  }
}
