import { isRecordObject, trustServerJson } from '../../api/narrow';
import type { RecordValues } from '../../api/types/recordValues';
import type { ComparisonOperator, Expression } from './expression';
import { isTruthy } from './isTruthy';

// Parsed sources are cached because the same modifiers are evaluated on every render.
const parsedSources = new Map<string, Expression | null>();

/**
 * Evaluates a compiled modifier (`invisible`, `readonly`, `required`, `column_invisible`) against the values being
 * edited. An absent attribute is false; an unreadable one is false too so the UI stays usable.
 */
export function evaluateModifier(source: string | undefined, values: RecordValues): boolean {
  if (source === undefined || source === '') {
    return false;
  }
  const expression = parse(source);
  return expression !== null && isTruthy(evaluate(expression, values));
}

/**
 * The value of a compiled expression, such as a button's `context` dict (`{'password': password}`), against the
 * values being edited; null when the source is absent or unreadable.
 */
export function evaluateExpression(source: string | undefined, values: RecordValues): unknown {
  const expression = source ? parse(source) : null;
  return expression === null ? null : evaluate(expression, values);
}

/** Field names an expression reads, so they can be fetched even when the view does not show them. */
export function modifierFieldNames(source: string | undefined): string[] {
  const expression = source ? parse(source) : null;
  const names = new Set<string>();
  collectFieldNames(expression, names);
  return [...names];
}

function parse(source: string): Expression | null {
  if (!parsedSources.has(source)) {
    let expression: Expression | null;
    try {
      const json: unknown = JSON.parse(source);
      expression = isRecordObject(json) ? trustServerJson<Expression>(json) : { value: isTruthy(json) };
    } catch {
      expression = null;
    }
    parsedSources.set(source, expression);
  }
  return parsedSources.get(source) ?? null;
}

function collectFieldNames(node: unknown, names: Set<string>): void {
  if (!isRecordObject(node)) {
    return;
  }
  const fieldName = node['field'];
  if (typeof fieldName === 'string') {
    names.add(fieldName);
  }
  for (const nested of Object.values(node)) {
    collectFieldNames(nested, names);
  }
}

function evaluate(expression: Expression, values: RecordValues): unknown {
  if ('field' in expression) {
    return fieldValue(values, expression.field);
  }
  if ('value' in expression) {
    return expression.value;
  }
  if ('list' in expression) {
    return expression.list;
  }
  if ('dict' in expression) {
    return Object.fromEntries(Object.entries(expression.dict).map(([key, entry]) => [key, evaluate(entry, values)]));
  }
  switch (expression.op) {
    case 'not':
      return !isTruthy(evaluate(expression.operand, values));
    case 'and': {
      // Python's: the first falsy operand, else the last one (`is_company and 'contact' or 'other'`).
      const left = evaluate(expression.left, values);
      return isTruthy(left) ? evaluate(expression.right, values) : left;
    }
    case 'or': {
      const left = evaluate(expression.left, values);
      return isTruthy(left) ? left : evaluate(expression.right, values);
    }
    default:
      return compare(expression.op, evaluate(expression.left, values), evaluate(expression.right, values));
  }
}

/** A many2one counts by its id and a missing value reads as false, like an empty Odoo field. */
function fieldValue(values: RecordValues, fieldName: string): unknown {
  const value = values[fieldName];
  if (value === undefined || value === null) {
    return false;
  }
  return Array.isArray(value) && value.length === 2 && typeof value[1] === 'string' ? value[0] : value;
}

function equal(left: unknown, right: unknown): boolean {
  if (Array.isArray(left) && Array.isArray(right)) {
    return left.length === right.length && left.every((item, index) => equal(item, right[index]));
  }
  return left === right;
}

function contains(container: unknown, item: unknown): boolean {
  if (Array.isArray(container)) {
    return container.some((element) => equal(element, item));
  }
  return typeof container === 'string' && typeof item === 'string' && container.includes(item);
}

function compare(operator: ComparisonOperator, left: unknown, right: unknown): boolean {
  switch (operator) {
    case '==':
      return equal(left, right);
    case '!=':
      return !equal(left, right);
    case 'in':
      return contains(right, left);
    case 'not in':
      return !contains(right, left);
  }
  const comparable =
    (typeof left === 'number' && typeof right === 'number') || (typeof left === 'string' && typeof right === 'string');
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
