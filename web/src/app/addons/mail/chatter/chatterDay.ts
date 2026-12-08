/** Chatter entries of one local day, under its separator. */
export interface ChatterDay<Entry> {
  key: string;
  label: string;
  entries: Entry[];
}

/** Entries arrive newest first; consecutive entries of the same local day share a separator. */
export function groupByDay<Entry extends { date: string }>(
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
