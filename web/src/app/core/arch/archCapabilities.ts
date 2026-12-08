import type { ArchElement } from '../api/types/viewArch';
import { ArchElementReader } from './archElementReader';
import type { EditablePosition } from './editablePosition';

/**
 * What the root of a list, kanban or form arch lets the user do, from Odoo's `create`, `edit`, `delete`, `editable`
 * and `can_open` attributes. The server already leaves out what the user's permissions refuse; the arch only takes
 * more away, it never adds.
 */
export class ArchCapabilities {
  readonly create: boolean;
  readonly edit: boolean;
  readonly delete: boolean;
  /** The list edits its rows in place, new lines at this end; null opens records in a form. */
  readonly editable: EditablePosition | null;
  /** Clicking a kanban card opens its record (`can_open="0"` keeps the Apps closed). */
  readonly open: boolean;

  private constructor(reader: ArchElementReader) {
    const editable = reader.attribute('editable');
    this.create = !reader.isFalse('create');
    this.edit = !reader.isFalse('edit');
    this.delete = !reader.isFalse('delete');
    this.editable = editable === 'top' || editable === 'bottom' ? editable : null;
    this.open = !reader.isFalse('can_open');
  }

  static of(arch: ArchElement | null | undefined): ArchCapabilities {
    return new ArchCapabilities(new ArchElementReader(arch ?? { tag: '', attrs: {}, children: [] }));
  }
}
