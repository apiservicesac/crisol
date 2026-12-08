import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Icon } from '../icon/icon';
import { IconButton } from '../iconButton/iconButton';
import { Select, type SelectOption } from '../select/select';
import { CalendarDay } from './calendarDay';

/**
 * Odoo's date picker: a month of days in the user's locale (the selected day filled, today ringed), the months before
 * and after, Today, and with `withTime` the hour and minute of the moment picked.
 */
@Component({
  selector: 'crisol-date-picker',
  imports: [Icon, IconButton, Select, TranslocoPipe],
  templateUrl: './datePicker.html',
  host: { class: 'block w-68 rounded-lg border border-line bg-surface p-2 shadow-overlay' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DatePicker {
  private readonly localeStore = inject(LocaleStore);

  readonly selected = input<Date | null>(null);
  readonly withTime = input(false);
  readonly picked = output<Date>();

  /** The first day of the month shown. */
  protected readonly month = signal(DatePicker.firstOfMonth(new Date()));
  protected readonly monthTitle = computed(() =>
    this.month().toLocaleDateString(this.localeStore.localeTag(), { month: 'long', year: 'numeric' }),
  );
  /** Sunday first in the United States, Monday elsewhere. */
  private readonly firstWeekday = computed(() => (this.localeStore.localeTag().endsWith('-US') ? 0 : 1));
  protected readonly weekdays = computed(() =>
    Array.from({ length: 7 }, (_, index) =>
      new Date(2024, 0, 7 + this.firstWeekday() + index).toLocaleDateString(this.localeStore.localeTag(), {
        weekday: 'narrow',
      }),
    ),
  );
  protected readonly days = computed<CalendarDay[]>(() => {
    const month = this.month();
    const offset = (month.getDay() - this.firstWeekday() + 7) % 7;
    const today = new Date().toDateString();
    const selected = this.selected()?.toDateString();
    return Array.from({ length: 42 }, (_, index) => {
      const date = new Date(month.getFullYear(), month.getMonth(), 1 - offset + index);
      return {
        date,
        label: date.getDate(),
        outside: date.getMonth() !== month.getMonth(),
        today: date.toDateString() === today,
        selected: date.toDateString() === selected,
      };
    });
  });
  protected readonly hours: SelectOption[] = DatePicker.numbers(24);
  protected readonly minutes: SelectOption[] = DatePicker.numbers(60);
  protected readonly hour = computed(() => String(this.selected()?.getHours() ?? 0));
  protected readonly minute = computed(() => String(this.selected()?.getMinutes() ?? 0));

  constructor() {
    effect(() => {
      const selected = this.selected();
      if (selected) {
        this.month.set(DatePicker.firstOfMonth(selected));
      }
    });
  }

  protected moveMonth(step: number): void {
    const month = this.month();
    this.month.set(new Date(month.getFullYear(), month.getMonth() + step, 1));
  }

  protected pickDay(day: Date): void {
    const time = this.selected() ?? new Date(0, 0, 1, 0, 0);
    this.picked.emit(this.withTime() ? DatePicker.at(day, time.getHours(), time.getMinutes()) : day);
  }

  protected pickToday(): void {
    const now = new Date();
    this.pickDay(new Date(now.getFullYear(), now.getMonth(), now.getDate()));
  }

  protected pickTime(hours: number, minutes: number): void {
    this.picked.emit(DatePicker.at(this.selected() ?? new Date(), hours, minutes));
  }

  private static at(day: Date, hours: number, minutes: number): Date {
    return new Date(day.getFullYear(), day.getMonth(), day.getDate(), hours, minutes);
  }

  private static firstOfMonth(date: Date): Date {
    return new Date(date.getFullYear(), date.getMonth(), 1);
  }

  private static numbers(count: number): SelectOption[] {
    return Array.from({ length: count }, (_, index) => ({
      value: String(index),
      label: String(index).padStart(2, '0'),
    }));
  }
}
