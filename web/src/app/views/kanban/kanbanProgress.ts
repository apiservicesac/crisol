import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { PythonLiteralParser } from '../../core/arch/pythonLiteralParser';
import { ServerJson } from '../../core/api/serverJson';
import { FieldPresentation } from '../../core/format/fieldPresentation';

export type ProgressTone = 'success' | 'warning' | 'danger' | 'info' | 'muted';

/**
 * Odoo's `<progressbar field="activity_state" colors='{"planned": "success"}' sum_field="expected_revenue"/>` of a
 * kanban: each column shows how its cards split by the field's values in those colors, and the sum of `sum_field`.
 */
export class KanbanProgress {
  private static readonly tones: readonly ProgressTone[] = ['success', 'warning', 'danger', 'info', 'muted'];

  private constructor(
    readonly field: string,
    readonly colors: ReadonlyMap<string, ProgressTone>,
    readonly sumField: string | null,
    /** How the sum reads (an amount with its currency); null without `sum_field`. */
    readonly sum: FieldPresentation | null,
  ) {}

  /** The arch's progress bar, null without one. */
  static of(arch: ArchElement, fields: FieldDescriptions): KanbanProgress | null {
    const element = ArchElementReader.children(arch).find((child) => child.tag === 'progressbar');
    const field = element?.attrs['field'];
    if (!element || !field) {
      return null;
    }
    const parsed = new PythonLiteralParser(element.attrs['colors'] ?? '{}').parse();
    const colors = new Map<string, ProgressTone>();
    for (const [value, tone] of Object.entries(ServerJson.isRecordObject(parsed) ? parsed : {})) {
      const known = KanbanProgress.tones.find((candidate) => candidate === tone);
      if (known) {
        colors.set(value, known);
      }
    }
    const sumField = element.attrs['sum_field'] ?? null;
    const sumDescription = sumField === null ? undefined : fields[sumField];
    return sumField !== null && sumDescription
      ? new KanbanProgress(
          field,
          colors,
          sumField,
          FieldPresentation.of({ tag: 'field', attrs: {}, children: [] }, sumDescription),
        )
      : new KanbanProgress(field, colors, null, null);
  }

  /** The fields its column reads from the cards: the split field, the summed one and an amount's currency. */
  fieldNames(): string[] {
    return [this.field, this.sumField, this.sum?.currencyField ?? null].filter((name): name is string => name !== null);
  }
}
