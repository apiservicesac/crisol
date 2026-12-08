import type { ArchElement } from '../../core/api/types/viewArch';

/** One `<app>` of a settings arch: an entry of the sidebar and its section. */
export interface SettingsApp {
  name: string;
  string: string;
  /** A Lucide icon name, as root menus name theirs. */
  logo: string | null;
  element: ArchElement;
}
