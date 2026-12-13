import type { ArchElement } from '../api/types/archElement';
import { ArchElementReader } from './archElementReader';
import type { EditablePosition } from './editablePosition';

export class ArchCapabilities {
  readonly create: boolean;
  readonly edit: boolean;
  readonly delete: boolean;
  readonly editable: EditablePosition | null;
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
