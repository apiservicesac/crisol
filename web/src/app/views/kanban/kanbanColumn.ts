import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import type { KanbanProgress, ProgressTone } from './kanbanProgress';
import type { Domain } from '../../core/api/types/domain';
import type { ArchElement } from '../../core/api/types/viewArch';
import type { RecordGroup } from '../../core/api/types/readGroup';
import { Skeleton } from '../../design/skeleton/skeleton';
import { injectGroupRecords } from '../list/groupedRecords';
import type { RecordOpening } from '../list/listView';
import { KanbanCard, type CardField } from './kanbanCard';

/**
 * A column of a grouped kanban: one group of read_group and its cards, with the arch's progress bar and sum, as Odoo's.
 */
@Component({
  selector: 'crisol-kanban-column',
  imports: [KanbanCard, Skeleton],
  template: `
    <h3 class="flex items-center justify-between px-1 pb-2 font-semibold">
      <span class="truncate">{{ group().label }}</span>
      <span class="text-sm font-medium text-muted">{{ group().count }}</span>
    </h3>
    @if (progress()) {
      <div class="flex items-center gap-3 px-1 pb-2.5">
        <div
          class="flex h-1.5 flex-1 overflow-hidden rounded-full bg-line"
          role="img"
          [attr.aria-label]="group().label"
        >
          @for (segment of segments(); track segment.value) {
            <span [class]="segment.classes" [style.width.%]="segment.percent" [attr.title]="segment.count"></span>
          }
        </div>
        @if (sum(); as total) {
          <span class="text-sm font-semibold whitespace-nowrap">{{ total }}</span>
        }
      </div>
    }
    <div class="flex flex-col gap-2.5">
      @if (groupRecords.query.isPending()) {
        <crisol-skeleton class="h-28 rounded-lg" />
      }
      @for (record of groupRecords.records(); track record.id) {
        <crisol-kanban-card
          [model]="model()"
          [record]="record"
          [fields]="fields()"
          [buttons]="buttons()"
          [openable]="openable()"
          (opened)="opened.emit({ recordId: record.id, recordIds: recordIds() })"
        />
      }
    </div>
  `,
  host: { class: 'flex w-72 shrink-0 flex-col rounded-lg bg-sunken p-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanColumn {
  private static readonly toneClasses: Record<ProgressTone, string> = {
    success: 'h-full bg-success',
    warning: 'h-full bg-warning',
    danger: 'h-full bg-danger',
    info: 'h-full bg-info',
    muted: 'h-full bg-line-strong',
  };

  readonly model = input.required<string>();
  readonly baseDomain = input.required<Domain>();
  readonly group = input.required<RecordGroup>();
  readonly fields = input.required<CardField[]>();
  readonly order = input.required<string>();
  /** The buttons and links of the arch's `<footer>`, on every card. */
  readonly buttons = input<ArchElement[]>([]);
  /** Whether clicking a card opens its record (Odoo's `can_open`). */
  readonly openable = input(true);
  readonly opened = output<RecordOpening>();
  /** The arch's `<progressbar>`: how the column's cards split and what they add up to. */
  readonly progress = input<KanbanProgress | null>(null);
  private readonly formatter = inject(FieldFormatter);

  protected readonly groupRecords = injectGroupRecords({
    model: this.model,
    baseDomain: this.baseDomain,
    group: this.group,
    fieldNames: computed(() => [
      ...this.fields().map((cardField) => cardField.name),
      ...(this.progress()?.fieldNames() ?? []),
    ]),
    order: this.order,
    expanded: computed(() => true),
  });
  protected readonly recordIds = computed(() => this.groupRecords.records().map((record) => record.id));

  /** The share of the cards of each value of the progress field, in its color (grey for the others). */
  protected readonly segments = computed(() => {
    const progress = this.progress();
    const records = this.groupRecords.records();
    if (!progress || records.length === 0) {
      return [];
    }
    const counts = new Map<string, number>();
    for (const record of records) {
      const value = String(record[progress.field] ?? '');
      counts.set(value, (counts.get(value) ?? 0) + 1);
    }
    return [...counts.entries()].map(([value, count]) => ({
      value,
      count,
      percent: (count / records.length) * 100,
      classes: KanbanColumn.toneClasses[progress.colors.get(value) ?? 'muted'],
    }));
  });
  protected readonly sum = computed(() => {
    const progress = this.progress();
    if (!progress?.sumField || !progress.sum) {
      return null;
    }
    const sumField = progress.sumField;
    const records = this.groupRecords.records();
    const total = records.reduce((sum, record) => sum + Number(record[sumField] || 0), 0);
    return this.formatter.formatAggregate(total, progress.sum, records);
  });
}
