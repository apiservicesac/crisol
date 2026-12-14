import type { ServerRecord } from '../../core/api/types/serverRecord';
import type { CalendarLayout } from './calendarArch';
import type { CalendarEvent } from './calendarEvent';
import { CalendarGrid } from './calendarGrid';

export class CalendarEvents {
  private static readonly palette = 12;

  static from(records: readonly ServerRecord[], layout: CalendarLayout): CalendarEvent[] {
    return records.flatMap((record) => {
      const start = CalendarEvents.moment(record[layout.dateStart], layout.allDay);
      if (!start) {
        return [];
      }
      const end = layout.dateStop ? CalendarEvents.moment(record[layout.dateStop], layout.allDay) : null;
      return [
        {
          id: record.id,
          title: CalendarEvents.text(layout.titleField ? record[layout.titleField] : null) || `#${String(record.id)}`,
          start,
          end,
          allDay: layout.allDay,
          color: CalendarEvents.color(layout.color ? record[layout.color] : null),
        },
      ];
    });
  }

  static onDay(events: readonly CalendarEvent[], day: Date): CalendarEvent[] {
    const iso = CalendarGrid.isoDay(day);
    return events
      .filter((event) => CalendarGrid.isoDay(event.start) === iso)
      .sort(
        (left, right) => Number(right.allDay) - Number(left.allDay) || left.start.getTime() - right.start.getTime(),
      );
  }

  private static moment(value: unknown, allDay: boolean): Date | null {
    if (typeof value !== 'string' || value === '') {
      return null;
    }
    if (allDay || /^\d{4}-\d{2}-\d{2}$/.test(value)) {
      const [year, month, day] = value.slice(0, 10).split('-').map(Number);
      return new Date(year ?? 1970, (month ?? 1) - 1, day ?? 1);
    }
    const moment = new Date(value);
    return Number.isNaN(moment.getTime()) ? null : moment;
  }

  private static text(value: unknown): string {
    if (Array.isArray(value)) {
      return typeof value[1] === 'string' ? value[1] : '';
    }
    return typeof value === 'string' ? value : '';
  }

  private static first(values: readonly unknown[]): unknown {
    return values[0];
  }

  private static color(value: unknown): number {
    const id: unknown = Array.isArray(value) ? CalendarEvents.first(value) : value;
    return typeof id === 'number' ? (id % (CalendarEvents.palette - 1)) + 1 : 7;
  }
}
