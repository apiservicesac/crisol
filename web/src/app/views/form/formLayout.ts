import type { ArchElement } from '../../core/api/types/viewArch';

export interface FormLayout {
  headerButtons: ArchElement[];
  statusbarFields: ArchElement[];
  sheetNodes: ArchElement[];
  buttonBox: ArchElement | null;
  chatter: boolean;
}
