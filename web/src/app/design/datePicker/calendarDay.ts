/** A day of the month grid of the date picker. */
export interface CalendarDay {
  date: Date;
  label: number;
  /** A day of the month before or after, shown to fill the weeks. */
  outside: boolean;
  today: boolean;
  selected: boolean;
  /** The day the keyboard is on. */
  focused: boolean;
  /** Between the start and the end of a range, or one of its ends. */
  inRange: boolean;
  rangeStart: boolean;
  rangeEnd: boolean;
}
