import { daysUntil, deadlineLabel } from './activityDeadline';

describe('activity deadlines', () => {
  const today = new Date(2026, 11, 6, 18, 30);

  it('counts whole days from the local today', () => {
    expect(daysUntil('2026-12-06', today)).toBe(0);
    expect(daysUntil('2026-12-09', today)).toBe(3);
    expect(daysUntil('2026-12-01', today)).toBe(-5);
  });

  it('names the deadline as Odoo does', () => {
    expect(deadlineLabel(0)).toEqual({ key: 'mail.dueToday', count: 0 });
    expect(deadlineLabel(1)).toEqual({ key: 'mail.dueTomorrow', count: 1 });
    expect(deadlineLabel(-1)).toEqual({ key: 'mail.dueYesterday', count: 1 });
    expect(deadlineLabel(-5)).toEqual({ key: 'mail.daysOverdue', count: 5 });
    expect(deadlineLabel(4)).toEqual({ key: 'mail.dueInDays', count: 4 });
  });
});
