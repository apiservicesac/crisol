import type { CalendarScale } from './calendarArch';

export interface CalendarRange {
  start: Date;
  end: Date;
}

export class CalendarGrid {
  static readonly firstHour = 7;
  static readonly lastHour = 21;

  static weekStart(day: Date): Date {
    const start = new Date(day.getFullYear(), day.getMonth(), day.getDate());
    start.setDate(start.getDate() - ((start.getDay() + 6) % 7));
    return start;
  }

  static addDays(day: Date, count: number): Date {
    return new Date(day.getFullYear(), day.getMonth(), day.getDate() + count);
  }

  static isoDay(day: Date): string {
    const month = String(day.getMonth() + 1).padStart(2, '0');
    const date = String(day.getDate()).padStart(2, '0');
    return `${String(day.getFullYear())}-${month}-${date}`;
  }

  static monthCells(day: Date): Date[] {
    const first = new Date(day.getFullYear(), day.getMonth(), 1);
    const start = CalendarGrid.weekStart(first);
    const last = new Date(day.getFullYear(), day.getMonth() + 1, 0);
    const weeks = Math.ceil((CalendarGrid.daysBetween(start, last) + 1) / 7);
    return Array.from({ length: weeks * 7 }, (_, index) => CalendarGrid.addDays(start, index));
  }

  static weekDays(day: Date): Date[] {
    const start = CalendarGrid.weekStart(day);
    return Array.from({ length: 7 }, (_, index) => CalendarGrid.addDays(start, index));
  }

  static range(scale: CalendarScale, day: Date): CalendarRange {
    const days = scale === 'month' ? CalendarGrid.monthCells(day) : CalendarGrid.weekDays(day);
    const first = days[0] ?? day;
    const last = days.at(-1) ?? day;
    return { start: first, end: CalendarGrid.addDays(last, 1) };
  }

  static step(scale: CalendarScale, day: Date, direction: number): Date {
    return scale === 'month'
      ? new Date(day.getFullYear(), day.getMonth() + direction, 1)
      : CalendarGrid.addDays(day, 7 * direction);
  }

  private static daysBetween(start: Date, end: Date): number {
    const utc = (day: Date): number => Date.UTC(day.getFullYear(), day.getMonth(), day.getDate());
    return Math.round((utc(end) - utc(start)) / 86_400_000);
  }
}
