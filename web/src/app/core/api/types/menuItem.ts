import type { Domain } from './domain';

export interface WindowAction {
  id: number;
  xml_id: string | false;
  path: string;
  name: string;
  model: string;
  view_modes: string[];
  domain: Domain;
  context: Record<string, unknown>;
  target: string;
  binding_model: string | false;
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
