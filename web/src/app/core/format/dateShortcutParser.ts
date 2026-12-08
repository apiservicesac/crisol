import { SearchText } from './searchText';

/**
 * What a date field reads besides its pattern: today, tomorrow and yesterday by name (Spanish or English), a shift
 * from the current value (`+3`, `-2s`, `+1m`, `+1a`: days, weeks, months, years) and a day and month without the
 * year (`8/12`, the current year). Null when the text is none of them.
 */
export class DateShortcutParser {
  private static readonly namedDays: Readonly<Record<string, number>> = {
    hoy: 0,
    today: 0,
    manana: 1,
    tomorrow: 1,
    ayer: -1,
    yesterday: -1,
  };
  private static readonly shift = /^([+-])\s*(\d+)\s*([dswmya])?$/;
  private static readonly dayAndMonth = /^(\d{1,2})[/.-](\d{1,2})$/;

  parse(text: string, current: Date | null, today: Date = new Date()): Date | null {
    const normalized = SearchText.normalizeSearchText(text);
    const base = DateShortcutParser.day(today);
    const named = DateShortcutParser.namedDays[normalized];
    if (named !== undefined) {
      return DateShortcutParser.addDays(base, named);
    }
    const shift = DateShortcutParser.shift.exec(normalized);
    if (shift) {
      const amount = (shift[1] === '-' ? -1 : 1) * Number(shift[2]);
      return DateShortcutParser.shifted(current ?? base, amount, shift[3] ?? 'd');
    }
    const dayAndMonth = DateShortcutParser.dayAndMonth.exec(normalized);
    if (dayAndMonth) {
      const month = Number(dayAndMonth[2]) - 1;
      const date = new Date(base.getFullYear(), month, Number(dayAndMonth[1]));
      return date.getMonth() === month ? date : null;
    }
    return null;
  }

  private static shifted(from: Date, amount: number, unit: string): Date {
    const date = new Date(from);
    if (unit === 'd') {
      date.setDate(date.getDate() + amount);
    } else if (unit === 's' || unit === 'w') {
      date.setDate(date.getDate() + 7 * amount);
    } else if (unit === 'm') {
      date.setMonth(date.getMonth() + amount);
    } else {
      date.setFullYear(date.getFullYear() + amount);
    }
    return date;
  }

  private static day(date: Date): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate());
  }

  private static addDays(date: Date, days: number): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
  }
}
