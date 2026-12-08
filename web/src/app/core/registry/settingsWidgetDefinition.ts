import type { AddonDefinition } from './addonDefinition';

/** A `<widget name="...">` of the settings form (Odoo's `res_config_dev_tool`). */
export interface SettingsWidgetDefinition extends AddonDefinition {
  name: string;
}
