import { DateShortcutParser } from './dateShortcutParser';

describe('DateShortcutParser', () => {
  const today = new Date(2026, 11, 8);
  const parser = new DateShortcutParser();

  it('reads days by name and shifts from the current value', () => {
    expect(parser.parse('Mañana', null, today)).toEqual(new Date(2026, 11, 9));
    expect(parser.parse('yesterday', null, today)).toEqual(new Date(2026, 11, 7));
    expect(parser.parse('+2s', new Date(2026, 0, 1), today)).toEqual(new Date(2026, 0, 15));
    expect(parser.parse('-1m', null, today)).toEqual(new Date(2026, 10, 8));
  });

  it('reads a day and month in the current year and nothing else', () => {
    expect(parser.parse('24/12', null, today)).toEqual(new Date(2026, 11, 24));
    expect(parser.parse('31/02', null, today)).toBeNull();
    expect(parser.parse('pronto', null, today)).toBeNull();
  });
});
