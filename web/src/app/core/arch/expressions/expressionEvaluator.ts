import { ServerJson } from '../../api/serverJson';
import type { RecordValues } from '../../api/types/recordValues';
import type { ComparisonOperator, Expression } from './expression';
import { Truthiness } from './truthiness';

// Parsed sources are cached because the same modifiers are evaluated on every render.

export class ExpressionEvaluator {
  private static readonly parsedSources = new Map<string, Expression | null>();

  /**
   * Evaluates a compiled modifier (`invisible`, `readonly`, `required`, `column_invisible`) against the values being
   * edited. An absent attribute is false; an unreadable one is false too so the UI stays usable.
   */
  static evaluateModifier(source: string | undefined, values: RecordValues): boolean {
    if (source === undefined || source === '') {
      return false;
    }
    const expression = ExpressionEvaluator.parse(source);
    return expression !== null && Truthiness.isTruthy(ExpressionEvaluator.evaluate(expression, values));
  }

  /**
   * The value of a compiled expression, such as a button's `context` dict (`{'password': password}`), against the
   * values being edited; null when the source is absent or unreadable.
   */
  static evaluateExpression(source: string | undefined, values: RecordValues): unknown {
    const expression = source ? ExpressionEvaluator.parse(source) : null;
    return expression === null ? null : ExpressionEvaluator.evaluate(expression, values);
  }

  /** Field names an expression reads, so they can be fetched even when the view does not show them. */
  static modifierFieldNames(source: string | undefined): string[] {
    const expression = source ? ExpressionEvaluator.parse(source) : null;
    const names = new Set<string>();
    ExpressionEvaluator.collectFieldNames(expression, names);
    return [...names];
  }

  private static parse(source: string): Expression | null {
    if (!ExpressionEvaluator.parsedSources.has(source)) {
      let expression: Expression | null;
      try {
        const json: unknown = JSON.parse(source);
        expression = ServerJson.isRecordObject(json)
          ? ServerJson.trustServerJson<Expression>(json)
          : { value: Truthiness.isTruthy(json) };
      } catch {
        expression = null;
      }
      ExpressionEvaluator.parsedSources.set(source, expression);
    }
    return ExpressionEvaluator.parsedSources.get(source) ?? null;
  }

  private static collectFieldNames(node: unknown, names: Set<string>): void {
    if (!ServerJson.isRecordObject(node)) {
      return;
    }
    const fieldName = node['field'];
    if (typeof fieldName === 'string') {
      names.add(fieldName);
    }
    for (const nested of Object.values(node)) {
      ExpressionEvaluator.collectFieldNames(nested, names);
    }
  }

  private static evaluate(expression: Expression, values: RecordValues): unknown {
    if ('field' in expression) {
      return ExpressionEvaluator.fieldValue(values, expression.field);
    }
    if ('value' in expression) {
      return expression.value;
    }
    if ('list' in expression) {
      return expression.list;
    }
    if ('dict' in expression) {
      return Object.fromEntries(
        Object.entries(expression.dict).map(([key, entry]) => [key, ExpressionEvaluator.evaluate(entry, values)]),
      );
    }
    switch (expression.op) {
      case 'not':
        return !Truthiness.isTruthy(ExpressionEvaluator.evaluate(expression.operand, values));
      case 'and': {
        // Python's: the first falsy operand, else the last one (`is_company and 'contact' or 'other'`).
        const left = ExpressionEvaluator.evaluate(expression.left, values);
        return Truthiness.isTruthy(left) ? ExpressionEvaluator.evaluate(expression.right, values) : left;
      }
      case 'or': {
        const left = ExpressionEvaluator.evaluate(expression.left, values);
        return Truthiness.isTruthy(left) ? left : ExpressionEvaluator.evaluate(expression.right, values);
      }
      default:
        return ExpressionEvaluator.compare(
          expression.op,
          ExpressionEvaluator.evaluate(expression.left, values),
          ExpressionEvaluator.evaluate(expression.right, values),
        );
    }
  }

  /** A many2one counts by its id and a missing value reads as false, like an empty Odoo field. */
  private static fieldValue(values: RecordValues, fieldName: string): unknown {
    const value = values[fieldName];
    if (value === undefined || value === null) {
      return false;
    }
    return Array.isArray(value) && value.length === 2 && typeof value[1] === 'string' ? value[0] : value;
  }

  private static equal(left: unknown, right: unknown): boolean {
    if (Array.isArray(left) && Array.isArray(right)) {
      return left.length === right.length && left.every((item, index) => ExpressionEvaluator.equal(item, right[index]));
    }
    return left === right;
  }

  private static contains(container: unknown, item: unknown): boolean {
    if (Array.isArray(container)) {
      return container.some((element) => ExpressionEvaluator.equal(element, item));
    }
    return typeof container === 'string' && typeof item === 'string' && container.includes(item);
  }

  private static compare(operator: ComparisonOperator, left: unknown, right: unknown): boolean {
    switch (operator) {
      case '==':
        return ExpressionEvaluator.equal(left, right);
      case '!=':
        return !ExpressionEvaluator.equal(left, right);
      case 'in':
        return ExpressionEvaluator.contains(right, left);
      case 'not in':
        return !ExpressionEvaluator.contains(right, left);
    }
    const comparable =
      (typeof left === 'number' && typeof right === 'number') ||
      (typeof left === 'string' && typeof right === 'string');
    if (!comparable) {
      return false;
    }
    switch (operator) {
      case '<':
        return left < right;
      case '<=':
        return left <= right;
      case '>':
        return left > right;
      case '>=':
        return left >= right;
    }
  }
}
