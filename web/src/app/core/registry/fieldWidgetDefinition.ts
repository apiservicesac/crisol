import type { FieldType } from '../api/types/fieldDescription';
import type { AddonDefinition } from './addonDefinition';
import type { WidgetDisplay } from './widgetDisplay';

/**
 * A field widget an app contributes, as Odoo's `registry.category("fields")`: the arch names it with `widget="..."`,
 * or without a name it edits every field of its types. Its component loads on first use, in its own chunk.
 */
export interface FieldWidgetDefinition extends AddonDefinition {
  /** The arch's `widget`; absent for the editor of `fieldTypes`. */
  name?: string;
  /** The field types it applies to; any type without. */
  fieldTypes?: readonly FieldType[];
  /** Only where the widget sits (a many2many in an edited list cell shows its tags); anywhere without. */
  displays?: readonly WidgetDisplay[];
}
