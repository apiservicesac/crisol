import type { FieldType } from '../api/types/fieldDescription';
import type { AddonDefinition } from './addonDefinition';
import type { WidgetDisplay } from './widgetDisplay';

export interface FieldWidgetDefinition extends AddonDefinition {
  name?: string;
  fieldTypes?: readonly FieldType[];
  displays?: readonly WidgetDisplay[];
}
