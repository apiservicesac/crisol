import type { FieldDescription } from '../../core/api/types/fieldDescription';

export class ListColumnWidth {
  private static readonly handle = 32;
  private static readonly byType: Readonly<Partial<Record<FieldDescription['type'], number>>> = {
    boolean: 72,
    integer: 112,
    float: 112,
    monetary: 124,
    date: 112,
    datetime: 156,
  };

  private static readonly characterWidth = 6.5;
  private static readonly headerPadding = 36;

  /** The fixed width of a column in pixels, wide enough for its title, or null when it shares what is left. */
  static of(field: FieldDescription, handle: boolean, label: string): number | null {
    if (handle) {
      return ListColumnWidth.handle;
    }
    const base = ListColumnWidth.byType[field.type];
    if (base === undefined) {
      return null;
    }
    return Math.max(base, Math.ceil(label.length * ListColumnWidth.characterWidth) + ListColumnWidth.headerPadding);
  }
}
