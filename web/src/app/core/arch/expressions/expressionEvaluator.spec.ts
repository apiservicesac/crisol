import type { RecordValues } from '../../api/types/recordValues';
import { ExpressionEvaluator } from './expressionEvaluator';

describe('evaluateModifier', () => {
  const record: RecordValues = {
    is_company: true,
    state: 'confirmed',
    amount: 120,
    country_id: [1, 'Peru'],
    tags: [],
  };

  it('reads a field with Python truthiness', () => {
    expect(ExpressionEvaluator.evaluateModifier('{"field":"is_company"}', record)).toBe(true);
    expect(ExpressionEvaluator.evaluateModifier('{"field":"tags"}', record)).toBe(false);
    expect(ExpressionEvaluator.evaluateModifier('{"field":"missing"}', record)).toBe(false);
  });

  it('negates and combines', () => {
    expect(ExpressionEvaluator.evaluateModifier('{"op":"not","operand":{"field":"is_company"}}', record)).toBe(false);
    const both = '{"op":"and","left":{"field":"is_company"},"right":{"field":"amount"}}';
    expect(ExpressionEvaluator.evaluateModifier(both, record)).toBe(true);
  });

  it('compares many2one values by id', () => {
    expect(
      ExpressionEvaluator.evaluateModifier('{"op":"==","left":{"field":"country_id"},"right":{"value":1}}', record),
    ).toBe(true);
  });

  it('checks membership and order', () => {
    const membership = '{"op":"in","left":{"field":"state"},"right":{"list":["draft","confirmed"]}}';
    expect(ExpressionEvaluator.evaluateModifier(membership, record)).toBe(true);
    expect(
      ExpressionEvaluator.evaluateModifier('{"op":">","left":{"field":"amount"},"right":{"value":100}}', record),
    ).toBe(true);
    expect(
      ExpressionEvaluator.evaluateModifier('{"op":">","left":{"field":"state"},"right":{"value":1}}', record),
    ).toBe(false);
  });

  it('treats absent or unreadable sources as false', () => {
    expect(ExpressionEvaluator.evaluateModifier(undefined, record)).toBe(false);
    expect(ExpressionEvaluator.evaluateModifier('not json', record)).toBe(false);
  });

  it('lists the fields an expression reads', () => {
    const source = '{"op":"or","left":{"field":"a"},"right":{"op":"not","operand":{"field":"b"}}}';
    expect(ExpressionEvaluator.modifierFieldNames(source)).toEqual(['a', 'b']);
  });
});

describe('evaluateExpression', () => {
  it('builds a dict from the values being edited', () => {
    const source = '{"dict":{"password":{"field":"password"},"country":{"field":"country_id"}}}';
    expect(ExpressionEvaluator.evaluateExpression(source, { password: 'secret', country_id: [1, 'Peru'] })).toEqual({
      password: 'secret',
      country: 1,
    });
  });

  it('gives null without a readable source', () => {
    expect(ExpressionEvaluator.evaluateExpression(undefined, {})).toBeNull();
    expect(ExpressionEvaluator.evaluateExpression('{', {})).toBeNull();
  });
});

describe('evaluateExpression with and / or', () => {
  it('answers an operand, as Python does', () => {
    const typeOf =
      '{"op":"or","left":{"op":"and","left":{"field":"is_company"},"right":{"value":"contact"}},"right":{"value":"other"}}';
    expect(ExpressionEvaluator.evaluateExpression(typeOf, { is_company: true })).toBe('contact');
    expect(ExpressionEvaluator.evaluateExpression(typeOf, { is_company: false })).toBe('other');
  });
});
