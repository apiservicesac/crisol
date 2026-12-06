import { StrftimeFormatter } from './strftimeFormatter';

describe('StrftimeFormatter', () => {
  const formatter = new StrftimeFormatter('es-PE');
  const moment = new Date(2026, 11, 6, 11, 35, 9);

  it("writes dates and times with the language's patterns", () => {
    expect(formatter.format(moment, '%d/%m/%Y %H:%M:%S')).toBe('06/12/2026 11:35:09');
    expect(formatter.format(new Date(2026, 0, 2, 15, 4, 0), '%m/%d/%y %I:%M %p')).toBe('01/02/26 03:04 PM');
  });

  it('keeps unknown directives and escapes percent signs', () => {
    expect(formatter.format(moment, '%Q %%')).toBe('%Q %');
  });
});
