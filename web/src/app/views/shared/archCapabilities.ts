import type { ArchElement } from '../../core/api/types/viewArch';
import { archDisables } from './archQueries';

/** Where a new line of an editable list goes (Odoo's `editable="top"` or `"bottom"`). */
export type EditablePosition = 'top' | 'bottom';

/**
 * What the root of a list, kanban or form arch lets the user do, from Odoo's `create`, `edit`, `delete` and
 * `editable` attributes. The server already leaves out what the user's permissions refuse; the arch only takes more
 * away, it never adds.
 */
export interface ArchCapabilities {
  create: boolean;
  edit: boolean;
  delete: boolean;
  /** The list edits its rows in place, new lines at this end; null opens records in a form. */
  editable: EditablePosition | null;
}

export function archCapabilities(arch: ArchElement | null | undefined): ArchCapabilities {
  const attrs = arch?.attrs ?? {};
  const editable = attrs['editable'];
  return {
    create: !archDisables(attrs['create']),
    edit: !archDisables(attrs['edit']),
    delete: !archDisables(attrs['delete']),
    editable: editable === 'top' || editable === 'bottom' ? editable : null,
  };
}
