import type { ArchElement } from '../../core/api/types/archElement';

export interface FormLayout {
  headerButtons: ArchElement[];
  statusbarFields: ArchElement[];
  sheetNodes: ArchElement[];
  buttonBox: ArchElement | null;
  chatter: boolean;
}
