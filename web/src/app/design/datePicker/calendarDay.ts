export interface CalendarDay {
  date: Date;
  label: number;
  outside: boolean;
  today: boolean;
  selected: boolean;
  focused: boolean;
  inRange: boolean;
  rangeStart: boolean;
  rangeEnd: boolean;
}
