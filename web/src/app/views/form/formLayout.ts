import type { ArchElement } from '../../core/api/types/viewArch';

/**
 * Where each part of a form arch renders: header buttons and statusbar, the sheet, the stat button box, and whether
 * the arch asks for the chatter (Odoo 19's `<chatter/>`).
 */
export interface FormLayout {
  headerButtons: ArchElement[];
  statusbarFields: ArchElement[];
  sheetNodes: ArchElement[];
  buttonBox: ArchElement | null;
  chatter: boolean;
}
