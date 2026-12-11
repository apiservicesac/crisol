import type { ArchElement } from '../../core/api/types/viewArch';

export interface SettingsApp {
  name: string;
  string: string;
  logo: string | null;
  element: ArchElement;
}
