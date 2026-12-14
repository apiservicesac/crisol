import {
  ChangeDetectionStrategy,
  Component,
  computed,
  effect,
  inject,
  input,
  output,
  signal,
  untracked,
} from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery, keepPreviousData } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import type { ArchElement } from '../../core/api/types/archElement';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { SearchContext } from '../../core/api/types/searchContext';
import { DateTimeFormatter } from '../../core/format/dateTimeFormatter';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Button } from '../../design/button/button';
import { ButtonGroup } from '../../design/buttonGroup/buttonGroup';
import { EmptyState } from '../../design/emptyState/emptyState';
import { Icon } from '../../design/icon/icon';
import { SegmentedControl, type SegmentedOption } from '../../design/segmentedControl/segmentedControl';
import type { RecordOpening } from '../list/listView';
import { CalendarArch, type CalendarScale } from './calendarArch';
import type { CalendarEvent } from './calendarEvent';
import { CalendarEvents } from './calendarEvents';
import { CalendarGrid } from './calendarGrid';
import { CalendarMiniMonth } from './calendarMiniMonth';

@Component({
  selector: 'crisol-calendar-view',
  imports: [Button, ButtonGroup, CalendarMiniMonth, EmptyState, Icon, SegmentedControl, TranslocoPipe],
  templateUrl: './calendarView.html',
  host: { class: 'grid min-h-full grid-cols-[minmax(0,1fr)_248px] border-t border-line bg-surface max-lg:grid-cols-1' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CalendarView {
  static readonly hourHeight = 44;
  static readonly maxEvents = 500;
  static readonly shownPerDay = 3;

  readonly model = input.required<string>();
  readonly domain = input.required<Domain>();
  readonly fields = input.required<FieldDescriptions>();
  readonly arch = input.required<ArchElement | null>();
  readonly context = input<SearchContext>({});
  readonly opened = output<RecordOpening>();

  private readonly recordApi = inject(RecordApi);
  private readonly transloco = inject(TranslocoService);
  private readonly localeStore = inject(LocaleStore);
  private readonly dates = inject(DateTimeFormatter);

  protected readonly hourHeight = CalendarView.hourHeight;
  protected readonly shownPerDay = CalendarView.shownPerDay;
  protected readonly hours = Array.from(
    { length: CalendarGrid.lastHour - CalendarGrid.firstHour },
    (_, index) => CalendarGrid.firstHour + index,
  );
  protected readonly day = signal(new Date());
  protected readonly scale = signal<CalendarScale>('month');
  protected readonly layout = computed(() => CalendarArch.read(this.arch(), this.fields()));
  protected readonly scales = computed<SegmentedOption[]>(() => [
    { value: 'week', label: this.transloco.translate('calendar.week') },
    { value: 'month', label: this.transloco.translate('calendar.month') },
  ]);
  protected readonly cells = computed(() => CalendarGrid.monthCells(this.day()));
  protected readonly weekDays = computed(() => CalendarGrid.weekDays(this.day()));
  protected readonly weekdayNames = computed(() => {
    const format = new Intl.DateTimeFormat(this.localeStore.localeTag(), { weekday: 'short' });
    return CalendarGrid.weekDays(new Date(2026, 0, 5)).map((day) => format.format(day));
  });
  protected readonly title = computed(() => {
    const locale = this.localeStore.localeTag();
    if (this.scale() === 'month') {
      return CalendarView.capitalize(
        new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' }).format(this.day()),
      );
    }
    const days = this.weekDays();
    return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long', year: 'numeric' }).formatRange(
      days[0] ?? this.day(),
      days.at(-1) ?? this.day(),
    );
  });
  protected readonly today = computed(() => CalendarGrid.isoDay(new Date()));

  private readonly query = injectQuery(() => {
    const layout = this.layout();
    const range = CalendarGrid.range(this.scale(), this.day());
    const bound = (day: Date): string => (layout?.allDay ? CalendarGrid.isoDay(day) : day.toISOString());
    const fields = layout
      ? [
          ...new Set(
            [layout.dateStart, layout.dateStop, layout.color, layout.titleField].filter((name) => name !== null),
          ),
        ]
      : [];
    return {
      ...this.recordApi.searchReadQuery(this.model(), {
        domain: layout
          ? [...this.domain(), [layout.dateStart, '>=', bound(range.start)], [layout.dateStart, '<', bound(range.end)]]
          : this.domain(),
        fields,
        limit: CalendarView.maxEvents,
        offset: 0,
        context: this.context(),
      }),
      placeholderData: keepPreviousData,
      enabled: layout !== null && this.model() !== '',
    };
  });
  protected readonly events = computed(() => {
    const layout = this.layout();
    return layout ? CalendarEvents.from(this.query.data()?.records ?? [], layout) : [];
  });
  protected readonly busyDays = computed(() => new Set(this.events().map((event) => CalendarGrid.isoDay(event.start))));
  protected readonly stale = computed(() => this.query.isPlaceholderData());

  constructor() {
    effect(() => {
      const layout = this.layout();
      untracked(() => {
        if (layout) {
          this.scale.set(layout.scale);
        }
      });
    });
  }

  private static capitalize(text: string): string {
    return text.charAt(0).toLocaleUpperCase() + text.slice(1);
  }

  protected iso(day: Date): string {
    return CalendarGrid.isoDay(day);
  }

  protected eventsOn(day: Date): CalendarEvent[] {
    return CalendarEvents.onDay(this.events(), day);
  }

  protected timedOn(day: Date): CalendarEvent[] {
    return this.eventsOn(day).filter((event) => !event.allDay);
  }

  protected allDayOn(day: Date): CalendarEvent[] {
    return this.eventsOn(day).filter((event) => event.allDay);
  }

  protected time(event: CalendarEvent): string {
    return this.dates.timeOfDay(event.start);
  }

  protected top(event: CalendarEvent): number {
    const hours = event.start.getHours() + event.start.getMinutes() / 60;
    return Math.max(0, (hours - CalendarGrid.firstHour) * CalendarView.hourHeight);
  }

  protected height(event: CalendarEvent): number {
    const duration = event.end ? (event.end.getTime() - event.start.getTime()) / 3_600_000 : 1;
    return Math.max(22, duration * CalendarView.hourHeight - 2);
  }

  protected color(event: CalendarEvent): string {
    return `var(--color-tag-${String(event.color)})`;
  }

  protected inMonth(day: Date): boolean {
    return day.getMonth() === this.day().getMonth();
  }

  protected chooseScale(value: string): void {
    this.scale.set(value === 'week' ? 'week' : 'month');
  }

  protected step(direction: number): void {
    this.day.set(CalendarGrid.step(this.scale(), this.day(), direction));
  }

  protected goToday(): void {
    this.day.set(new Date());
  }

  protected showWeek(day: Date): void {
    this.day.set(day);
    this.scale.set('week');
  }

  protected open(event: CalendarEvent): void {
    this.opened.emit({ recordId: event.id, recordIds: this.events().map((candidate) => candidate.id) });
  }
}
