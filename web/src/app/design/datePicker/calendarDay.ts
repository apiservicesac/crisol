/** A day of the month grid of the date picker. */
export interface CalendarDay {
  date: Date;
  label: number;
  /** A day of the month before or after, shown to fill the weeks. */
  outside: boolean;
  today: boolean;
  selected: boolean;
}
