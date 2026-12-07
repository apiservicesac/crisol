/** A record segment of the URL: an id or `new` for a record being created. */
export type RecordReference = number | 'new';

/**
 * One screen of the breadcrumb stack, as Odoo's router keeps it: the action (by its URL path), the record that
 * opened it (`activeId`) and the record it shows (`resId`, null for the list or kanban of the action).
 */
export interface ActionStackEntry {
  path: string;
  activeId: number | null;
  resId: RecordReference | null;
}
