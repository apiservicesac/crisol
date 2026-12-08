import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import type { Domain } from '../../core/api/types/domain';
import type { ArchElement } from '../../core/api/types/viewArch';
import type { RecordGroup } from '../../core/api/types/readGroup';
import { Skeleton } from '../../design/skeleton/skeleton';
import { injectGroupRecords } from '../list/groupedRecords';
import type { RecordOpening } from '../list/listView';
import { KanbanCard, type CardField } from './kanbanCard';

/** A column of a grouped kanban: one group of read_group and its cards. */
@Component({
  selector: 'crisol-kanban-column',
  imports: [KanbanCard, Skeleton],
  template: `
    <h3 class="flex items-center justify-between px-1 pb-2 font-semibold">
      <span class="truncate">{{ group().label }}</span>
      <span class="text-sm font-medium text-muted">{{ group().count }}</span>
    </h3>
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
  host: { class: 'flex w-80 shrink-0 flex-col rounded-lg bg-sunken p-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanColumn {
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

  protected readonly groupRecords = injectGroupRecords({
    model: this.model,
    baseDomain: this.baseDomain,
    group: this.group,
    fieldNames: computed(() => this.fields().map((cardField) => cardField.name)),
    order: this.order,
    expanded: computed(() => true),
  });
  protected readonly recordIds = computed(() => this.groupRecords.records().map((record) => record.id));
}
