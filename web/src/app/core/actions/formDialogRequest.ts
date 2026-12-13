import type { ArchElement } from '../api/types/archElement';

export interface FormDialogRequest {
  model: string;
  resId: number | null;
  title: string;
  context: Record<string, unknown>;
  viewXmlId: string | null;
  arch?: ArchElement | null;
  recordDialog?: boolean;
}
