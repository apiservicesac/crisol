import type { RecordValues } from '../../core/api/types/recordValues';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import type { BadgeTone } from '../../design/badge/badge';

/**
 * Odoo's `decoration-success="state == 'sale'"` (and `info`, `warning`, `danger`, `primary`, `muted`) on a field:
 * the tone of its badge for a record, the first decoration whose expression holds; neutral when none does.
 */
export class DecorationTone {
  private static readonly tones: readonly (readonly [string, BadgeTone])[] = [
    ['decoration-danger', 'danger'],
    ['decoration-warning', 'warning'],
    ['decoration-success', 'success'],
    ['decoration-info', 'info'],
    ['decoration-primary', 'accent'],
    ['decoration-muted', 'neutral'],
  ];

  static of(element: ArchElement, record: RecordValues): BadgeTone {
    return (
      DecorationTone.tones.find(
        ([attribute]) =>
          element.attrs[attribute] !== undefined &&
          ExpressionEvaluator.evaluateModifier(element.attrs[attribute], record),
      )?.[1] ?? 'neutral'
    );
  }
}
