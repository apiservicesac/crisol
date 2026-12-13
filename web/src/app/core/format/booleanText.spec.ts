import { BooleanText } from './booleanText';

describe('BooleanText', () => {
  it('reads the true and false spellings of views and settings', () => {
    expect([true, '1', 'True', 'true'].every((value) => BooleanText.isTrue(value))).toBe(true);
    expect([false, '0', 'False', 'false'].every((value) => BooleanText.isFalse(value))).toBe(true);
    expect(BooleanText.isTrue('yes')).toBe(false);
    expect(BooleanText.isFalse(undefined)).toBe(false);
  });
});
