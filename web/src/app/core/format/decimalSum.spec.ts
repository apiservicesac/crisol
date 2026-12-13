import { DecimalSum } from './decimalSum';

describe('DecimalSum', () => {
  it('adds amounts exactly, whether the server sends numbers or decimal text', () => {
    expect(DecimalSum.of([0.1, 0.2])).toBe('0.3');
    expect(DecimalSum.of(['1234.50', 0.25, '-0.75'])).toBe('1234.00');
    expect(DecimalSum.of([3, 4])).toBe('7');
  });

  it('skips empty values and answers zero without any', () => {
    expect(DecimalSum.of([false, null, undefined, '', 5])).toBe('5');
    expect(DecimalSum.of([])).toBe('0');
    expect(DecimalSum.of([-0.5, 0.25])).toBe('-0.25');
  });
});
