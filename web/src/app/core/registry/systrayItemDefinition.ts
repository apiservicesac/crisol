import type { AddonDefinition } from './addonDefinition';

/** An icon of the navbar's systray (the activity menu, the inbox bell), left of the company and the user menu. */
export interface SystrayItemDefinition extends AddonDefinition {
  name: string;
  /** Lower first. */
  sequence: number;
}
