export type RecordReference = number | 'new';

export interface ActionStackEntry {
  path: string;
  activeId: number | null;
  resId: RecordReference | null;
}
