import { DecorationTone } from './decorationTone';

describe('DecorationTone', () => {
  const equals = (value: string) => JSON.stringify({ op: '==', left: { field: 'state' }, right: { value } });
  const field = {
    tag: 'field',
    attrs: { name: 'state', 'decoration-success': equals('sale'), 'decoration-danger': equals('cancel') },
    children: [],
  };

  it('tints a badge with the first decoration that holds for the record', () => {
    expect(DecorationTone.of(field, { state: 'sale' })).toBe('success');
    expect(DecorationTone.of(field, { state: 'cancel' })).toBe('danger');
    expect(DecorationTone.of(field, { state: 'draft' })).toBe('neutral');
  });
});
