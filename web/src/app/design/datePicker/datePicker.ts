import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Button } from '../button/button';
import { Icon } from '../icon/icon';
import type { CalendarCell } from './calendarCell';
import type { CalendarDay } from './calendarDay';

export type CalendarView = 'days' | 'months' | 'years';
export type RangeRole = 'start' | 'end';

/**
 * The date picker: a month of days in the user's locale (today ringed, the chosen day filled, the keyboard's day
 * tinted, a range's days on the accent's soft tone), whose title climbs to the months of the year and the years of
 * the decade. Today and Clear at its foot; with `withTime` the hour and minute (typed or stepped by five) and Apply,
 * as a date and time is only kept once applied.
 */
@Component({
  selector: 'crisol-date-picker',
  imports: [Button, Icon, TranslocoPipe],
  templateUrl: './datePicker.html',
  host: {
    class:
      'block w-67 animate-pop-in rounded-lg border border-line bg-surface px-2.5 pt-2.5 pb-2 shadow-overlay select-none',
    role: 'dialog',
    '[attr.aria-label]': 'label',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DatePicker {
  private static readonly minuteStep = 5;
  private readonly localeStore = inject(LocaleStore);
  protected readonly label = inject(TranslocoService).translate('datePicker.label');

  readonly selected = input<Date | null>(null);
  readonly withTime = input(false);
  readonly rangeStart = input<Date | null>(null);
  readonly rangeEnd = input<Date | null>(null);
  /** Which end of a range this field is, announced over the days. */
  readonly rangeRole = input<RangeRole | null>(null);
  readonly picked = output<Date>();
  readonly cleared = output();

  protected readonly view = signal<CalendarView>('days');
  /** The first day of the month shown. */
  protected readonly month = signal(DatePicker.firstOfMonth(new Date()));
  protected readonly focused = signal(DatePicker.day(new Date()));
  /** A date and time picked but not applied yet. */
  private readonly pending = signal<Date | null>(null);
  protected readonly hour = signal(9);
  protected readonly minute = signal(0);

  private readonly locale = computed(() => this.localeStore.localeTag());
  protected readonly chosen = computed(() => this.pending() ?? this.selected());
  protected readonly title = computed(() => {
    const month = this.month();
    if (this.view() === 'days') {
      return `${month.toLocaleDateString(this.locale(), { month: 'long' })} ${String(month.getFullYear())}`;
    }
    if (this.view() === 'months') {
      return String(month.getFullYear());
    }
    const decade = Math.floor(month.getFullYear() / 10) * 10;
    return `${String(decade)} – ${String(decade + 9)}`;
  });
  /** Sunday first in the United States, Monday elsewhere. */
  private readonly firstWeekday = computed(() => (this.locale().endsWith('-US') ? 0 : 1));
  protected readonly weekdays = computed(() =>
    Array.from({ length: 7 }, (_, index) =>
      new Date(2024, 0, 7 + this.firstWeekday() + index).toLocaleDateString(this.locale(), { weekday: 'narrow' }),
    ),
  );
  protected readonly days = computed<CalendarDay[]>(() => {
    const month = this.month();
    const offset = (month.getDay() - this.firstWeekday() + 7) % 7;
    const today = new Date().toDateString();
    const chosen = this.chosen()?.toDateString();
    const focused = this.focused().toDateString();
    const rangeStart = this.rangeStart();
    const rangeEnd = this.rangeEnd();
    const start = rangeStart ? DatePicker.day(rangeStart) : null;
    const end = rangeEnd ? DatePicker.day(rangeEnd) : null;
    return Array.from({ length: 42 }, (_, index) => {
      const date = new Date(month.getFullYear(), month.getMonth(), 1 - offset + index);
      const isStart = start !== null && end !== null && date.getTime() === start.getTime();
      const isEnd = start !== null && end !== null && date.getTime() === end.getTime();
      return {
        date,
        label: date.getDate(),
        outside: date.getMonth() !== month.getMonth(),
        today: date.toDateString() === today,
        selected: date.toDateString() === chosen || isStart || isEnd,
        focused: date.toDateString() === focused,
        inRange: start !== null && end !== null && date > start && date < end,
        rangeStart: isStart,
        rangeEnd: isEnd,
      };
    });
  });
  protected readonly months = computed<CalendarCell[]>(() => {
    const year = this.month().getFullYear();
    const chosen = this.chosen();
    const now = new Date();
    return Array.from({ length: 12 }, (_, index) => ({
      value: index,
      label: new Date(year, index, 1).toLocaleDateString(this.locale(), { month: 'short' }),
      outside: false,
      current: now.getFullYear() === year && now.getMonth() === index,
      selected: chosen?.getFullYear() === year && chosen.getMonth() === index,
    }));
  });
  protected readonly years = computed<CalendarCell[]>(() => {
    const decade = Math.floor(this.month().getFullYear() / 10) * 10;
    const chosen = this.chosen();
    return Array.from({ length: 12 }, (_, index) => {
      const year = decade - 1 + index;
      return {
        value: year,
        label: String(year),
        outside: index === 0 || index === 11,
        current: new Date().getFullYear() === year,
        selected: chosen?.getFullYear() === year,
      };
    });
  });

  constructor() {
    effect(() => {
      const selected = this.selected();
      const shown = selected ?? new Date();
      this.month.set(DatePicker.firstOfMonth(shown));
      this.focused.set(DatePicker.day(shown));
      this.hour.set(selected?.getHours() ?? 9);
      this.minute.set(selected?.getMinutes() ?? 0);
      this.pending.set(null);
    });
  }

  /** The arrows, Page Up and Page Down from the field: the keyboard's day moves; Enter picks it. */
  handleKey(event: KeyboardEvent): boolean {
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
    const step = steps[event.key];
    if (step !== undefined) {
      this.moveFocus(DatePicker.addDays(this.focused(), step));
      return true;
    }
    if (event.key === 'PageUp' || event.key === 'PageDown') {
      const focused = this.focused();
      this.moveFocus(
        new Date(focused.getFullYear(), focused.getMonth() + (event.key === 'PageUp' ? -1 : 1), focused.getDate()),
      );
      return true;
    }
    return false;
  }

  pickFocused(): void {
    this.pickDay(this.focused());
  }

  protected step(direction: number): void {
    const month = this.month();
    const years = this.view() === 'months' ? 1 : this.view() === 'years' ? 10 : 0;
    this.month.set(
      years === 0
        ? new Date(month.getFullYear(), month.getMonth() + direction, 1)
        : new Date(month.getFullYear() + direction * years, month.getMonth(), 1),
    );
  }

  protected climb(): void {
    this.view.set(this.view() === 'days' ? 'months' : 'years');
  }

  protected pickMonth(month: number): void {
    this.month.set(new Date(this.month().getFullYear(), month, 1));
    this.view.set('days');
  }

  protected pickYear(year: number): void {
    this.month.set(new Date(year, this.month().getMonth(), 1));
    this.view.set('months');
  }

  protected pickDay(day: Date): void {
    this.focused.set(DatePicker.day(day));
    if (this.withTime()) {
      this.pending.set(DatePicker.at(day, this.hour(), this.minute()));
      return;
    }
    this.picked.emit(DatePicker.day(day));
  }

  protected pickToday(): void {
    const now = new Date();
    if (this.withTime()) {
      const minutes = (Math.round(now.getMinutes() / DatePicker.minuteStep) * DatePicker.minuteStep) % 60;
      this.picked.emit(DatePicker.at(now, now.getHours(), minutes));
      return;
    }
    this.picked.emit(DatePicker.day(now));
  }

  protected apply(): void {
    this.picked.emit(DatePicker.at(this.chosen() ?? this.focused(), this.hour(), this.minute()));
  }

  protected typeHour(event: Event): void {
    this.hour.set(DatePicker.typedNumber(event, this.hour(), 23));
    this.retime();
  }

  protected typeMinute(event: Event): void {
    this.minute.set(DatePicker.typedNumber(event, this.minute(), 59));
    this.retime();
  }

  /** Five minutes earlier or later, carrying into the hour. */
  protected stepMinutes(direction: number): void {
    const total = (this.hour() * 60 + this.minute() + direction * DatePicker.minuteStep + 24 * 60) % (24 * 60);
    this.hour.set(Math.floor(total / 60));
    this.minute.set(total % 60);
    this.retime();
  }

  protected cellClasses(cell: CalendarCell): string {
    const tone = cell.selected
      ? 'bg-accent text-on-accent dark:text-canvas'
      : (cell.outside ? 'text-placeholder ' : 'text-ink ') +
        (cell.current ? 'text-accent shadow-[inset_0_0_0_1.5px_var(--color-accent)] ' : '') +
        'hover:bg-hover-strong';
    return `h-11 rounded-md text-sm first-letter:uppercase ${tone}`;
  }

  protected padded(value: number): string {
    return String(value).padStart(2, '0');
  }

  private retime(): void {
    const pending = this.pending();
    if (pending) {
      this.pending.set(DatePicker.at(pending, this.hour(), this.minute()));
    }
  }

  private moveFocus(day: Date): void {
    this.focused.set(day);
    this.month.set(DatePicker.firstOfMonth(day));
    this.view.set('days');
  }

  private static typedNumber(event: Event, fallback: number, maximum: number): number {
    if (!(event.target instanceof HTMLInputElement)) {
      return fallback;
    }
    const value = Number.parseInt(event.target.value.replace(/\D/g, ''), 10);
    return Number.isNaN(value) ? fallback : Math.max(0, Math.min(maximum, value));
  }

  private static at(day: Date, hours: number, minutes: number): Date {
    return new Date(day.getFullYear(), day.getMonth(), day.getDate(), hours, minutes);
  }

  private static day(date: Date): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate());
  }

  private static addDays(date: Date, days: number): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
  }

  private static firstOfMonth(date: Date): Date {
    return new Date(date.getFullYear(), date.getMonth(), 1);
  }
}
