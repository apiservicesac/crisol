/** A month or a year of the date picker's month and year views. */
export interface CalendarCell {
  value: number;
  label: string;
  /** A year of the decades before or after. */
  outside: boolean;
  current: boolean;
  selected: boolean;
}
