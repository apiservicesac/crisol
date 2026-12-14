import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { LocaleStore } from '../../core/i18n/localeStore';
import { CalendarGrid } from './calendarGrid';

@Component({
  selector: 'crisol-calendar-mini-month',
  template: `
    <p class="m-0 mb-2 px-1 font-medium text-ink">{{ title() }}</p>
    <div class="grid grid-cols-7 text-center text-xs text-subtle">
      @for (name of weekdayNames(); track $index) {
        <span class="py-1">{{ name }}</span>
      }
    </div>
    <div class="grid grid-cols-7 gap-y-0.5 text-center text-sm">
      @for (day of cells(); track day.getTime()) {
        <button
          type="button"
          class="relative mx-auto grid size-7 place-items-center rounded-full transition-colors duration-100 hover:bg-hover"
          [class]="
            iso(day) === selected()
              ? 'bg-accent font-semibold text-on-accent hover:bg-accent'
              : day.getMonth() === month().getMonth()
                ? 'text-ink'
                : 'text-subtle'
          "
          [attr.aria-label]="iso(day)"
          (click)="picked.emit(day)"
        >
          {{ day.getDate() }}
          @if (busy().has(iso(day))) {
            <span
              class="absolute bottom-0.5 size-1 rounded-full"
              [class]="iso(day) === selected() ? 'bg-on-accent' : 'bg-accent'"
            ></span>
          }
        </button>
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CalendarMiniMonth {
  readonly month = input.required<Date>();
  readonly busy = input.required<ReadonlySet<string>>();
  readonly picked = output<Date>();

  private readonly localeStore = inject(LocaleStore);

  protected readonly cells = computed(() => CalendarGrid.monthCells(this.month()));
  protected readonly selected = computed(() => CalendarGrid.isoDay(this.month()));
  protected readonly title = computed(() => {
    const text = new Intl.DateTimeFormat(this.localeStore.localeTag(), { month: 'long', year: 'numeric' }).format(
      this.month(),
    );
    return text.charAt(0).toLocaleUpperCase() + text.slice(1);
  });
  protected readonly weekdayNames = computed(() => {
    const format = new Intl.DateTimeFormat(this.localeStore.localeTag(), { weekday: 'narrow' });
    return CalendarGrid.weekDays(new Date(2026, 0, 5)).map((day) => format.format(day));
  });

  protected iso(day: Date): string {
    return CalendarGrid.isoDay(day);
  }
}
