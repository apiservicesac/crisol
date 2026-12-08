import type { ChatterDay } from './chatterDay';

export class ChatterDays {
  /** Entries arrive newest first; consecutive entries of the same local day share a separator. */
  static groupByDay<Entry extends { date: string }>(
    entries: readonly Entry[],
    dayLabel: (date: Date) => string,
  ): ChatterDay<Entry>[] {
    const days: ChatterDay<Entry>[] = [];
    for (const entry of entries) {
      const date = new Date(entry.date);
      const key = date.toDateString();
      const last = days.at(-1);
      if (last?.key === key) {
        last.entries.push(entry);
      } else {
        days.push({ key, label: dayLabel(date), entries: [entry] });
      }
    }
    return days;
  }
}
