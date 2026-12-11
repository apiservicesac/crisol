import type { AddonDefinition } from './addonDefinition';

export interface SystrayItemDefinition extends AddonDefinition {
  name: string;
  sequence: number;
}
