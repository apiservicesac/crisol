import type { RecordValues } from '../../core/api/types/recordValues';
import type { ArchElement } from '../../core/api/types/archElement';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import type { BadgeTone } from '../../design/badge/badge';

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
