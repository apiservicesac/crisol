import type { AddonDefinition } from './addonDefinition';

export interface ViewTypeDefinition extends AddonDefinition {
  viewType: string;
  icon: string;
  label: string;
}
