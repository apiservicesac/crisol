import type { Domain } from './domain';

export interface WindowAction {
  id: number;
  /** External identifier (`base.action_partners`), false for actions created through the API. */
  xml_id: string | false;
  /** Segment of the URL: `/crisol/contacts`. */
  path: string;
  name: string;
  model: string;
  view_modes: string[];
  domain: Domain;
  context: Record<string, unknown>;
  /** `new` opens the action in a dialog (a wizard); `current` in the main area. */
  target: string;
  /** The model whose form gear lists the action (Odoo's `binding_model_id`), false for none. */
  binding_model: string | false;
  /** What the view shows while it has no records (Odoo's `o_view_nocontent`), false without one. */
  help: string | false;
}

export interface MenuItem {
  id: number;
  name: string;
  sequence: number;
  icon?: string | null;
  color?: string | null;
  action: WindowAction | null;
  children: MenuItem[];
}
