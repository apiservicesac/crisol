import { StrftimeParser } from './strftimeParser';

describe('StrftimeParser', () => {
  const parser = new StrftimeParser('es-PE');

  it("reads dates and times typed in the language's patterns", () => {
    expect(parser.parse('06/12/2026', '%d/%m/%Y')).toEqual(new Date(2026, 11, 6));
    expect(parser.parse('6-12-2026 9:05', '%d/%m/%Y %H:%M')).toEqual(new Date(2026, 11, 6, 9, 5));
    expect(parser.parse('01/02/26 03:04 PM', '%m/%d/%y %I:%M %p')).toEqual(new Date(2026, 0, 2, 15, 4));
    expect(parser.parse('7 diciembre 2026', '%d %B %Y')).toEqual(new Date(2026, 11, 7));
  });

  it('refuses text that does not fit or days that do not exist', () => {
    expect(parser.parse('31/02/2026', '%d/%m/%Y')).toBeNull();
    expect(parser.parse('mañana', '%d/%m/%Y')).toBeNull();
    expect(parser.parse('06/12/2026 25:00', '%d/%m/%Y %H:%M')).toBeNull();
  });
});
