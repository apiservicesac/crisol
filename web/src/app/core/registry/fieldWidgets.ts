import { InjectionToken, type Provider } from '@angular/core';
import type { FieldWidgetDefinition } from './fieldWidgetDefinition';

/** Every field widget of the client: each app (`provideViews`, `provideBase`, `provideMail`…) adds its own. */
export const FIELD_WIDGETS = new InjectionToken<readonly (readonly FieldWidgetDefinition[])[]>('FIELD_WIDGETS');

/** Registers field widgets; a later registration of the same name and type wins, so an app can replace one. */
export function provideFieldWidgets(definitions: readonly FieldWidgetDefinition[]): Provider {
  return { provide: FIELD_WIDGETS, useValue: definitions, multi: true };
}
