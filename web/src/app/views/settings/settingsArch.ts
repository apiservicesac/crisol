import type { ArchElement } from '../../core/api/types/archElement';

export interface SettingsApp {
  name: string;
  string: string;
  logo: string | null;
  element: ArchElement;
}
