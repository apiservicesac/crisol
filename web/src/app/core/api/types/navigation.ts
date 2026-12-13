import type { MenuItem, WindowAction } from './menuItem';

export interface NavigationMenu {
  id: number;
  name: string;
  sequence: number;
  icon?: string | null;
  color?: string | null;
  action_id: number | null;
  children: NavigationMenu[];
}

export interface Navigation {
  actions: WindowAction[];
  menus: NavigationMenu[];
}

export interface ResolvedNavigation {
  actions: WindowAction[];
  menus: MenuItem[];
}
