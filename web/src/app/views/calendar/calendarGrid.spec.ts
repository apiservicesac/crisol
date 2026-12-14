import { CalendarGrid } from './calendarGrid';

describe('CalendarGrid', () => {
  it('lays a month out in whole weeks from Monday', () => {
    const cells = CalendarGrid.monthCells(new Date(2026, 11, 14));
    expect(cells.length).toBe(35);
    expect(CalendarGrid.isoDay(cells[0] ?? new Date())).toBe('2026-11-30');
    expect(CalendarGrid.isoDay(cells.at(-1) ?? new Date())).toBe('2027-01-03');
  });

  it('answers the range a scale shows and steps through it', () => {
    const week = CalendarGrid.range('week', new Date(2026, 11, 17));
    expect([CalendarGrid.isoDay(week.start), CalendarGrid.isoDay(week.end)]).toEqual(['2026-12-14', '2026-12-21']);
    expect(CalendarGrid.isoDay(CalendarGrid.step('month', new Date(2026, 11, 31), 1))).toBe('2027-01-01');
    expect(CalendarGrid.isoDay(CalendarGrid.step('week', new Date(2026, 11, 14), -1))).toBe('2026-12-07');
  });
});
