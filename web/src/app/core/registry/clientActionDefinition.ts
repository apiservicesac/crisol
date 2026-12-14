import type { AddonDefinition } from './addonDefinition';

export interface ClientActionDefinition extends AddonDefinition {
  tag: string;
  label: string;
}
