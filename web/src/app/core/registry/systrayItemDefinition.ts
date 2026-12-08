import type { AddonDefinition } from './addonDefinition';

/** An icon of the navbar's systray (the messages, the activity menu), left of the company and the user menu. */
export interface SystrayItemDefinition extends AddonDefinition {
  name: string;
  /** Higher first (leftmost), as Odoo's navbar: messages 25, activities 20. */
  sequence: number;
}
