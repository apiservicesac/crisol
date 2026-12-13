import type { ArchElement } from './archElement';

export interface ViewDescription {
  xml_id: string | null;
  arch: ArchElement;
}
