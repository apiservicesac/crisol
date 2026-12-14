import { CalendarEvents } from './calendarEvents';

describe('CalendarEvents', () => {
  const layout = {
    dateStart: 'date_deadline',
    dateStop: null,
    color: 'user_id',
    scale: 'month' as const,
    titleField: 'summary',
    allDay: true,
  };

  it('reads dates as local days, titles and a colour per related record', () => {
    const events = CalendarEvents.from(
      [
        { id: 4, date_deadline: '2026-12-14', summary: 'Call Andina', user_id: [2, 'Ana'] },
        { id: 5, date_deadline: false, summary: 'No date' },
      ],
      layout,
    );
    expect(events.length).toBe(1);
    expect(events[0]?.start.getDate()).toBe(14);
    expect(events[0]?.title).toBe('Call Andina');
    expect(events[0]?.color).toBe(3);
    expect(CalendarEvents.onDay(events, new Date(2026, 11, 14)).map((event) => event.id)).toEqual([4]);
  });
});
