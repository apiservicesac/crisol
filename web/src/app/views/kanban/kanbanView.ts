import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import type { Domain } from '../../core/api/types/domain';
import type { ArchElement } from '../../core/api/types/viewArch';
import type { ReadGroupResult } from '../../core/api/types/readGroup';
import type { ServerRecord } from '../../core/api/types/recordValues';
import type { RecordOpening } from '../list/listView';
import { AppCard } from './appCard';
import { KanbanCard, type CardField } from './kanbanCard';
import { KanbanColumn } from './kanbanColumn';
import type { KanbanProgress } from './kanbanProgress';

@Component({
  selector: 'crisol-kanban-view',
  imports: [AppCard, KanbanCard, KanbanColumn],
  template: `
    @if (grouped(); as groupResult) {
      <div class="flex min-h-full items-start gap-3 overflow-x-auto px-4 pt-1 pb-18">
        @for (group of groupResult.groups; track group.label) {
          <crisol-kanban-column
            [model]="model()"
            [baseDomain]="domain()"
            [group]="group"
            [fields]="fields()"
            [order]="order()"
            [buttons]="buttons()"
            [openable]="openable()"
            [progress]="progress()"
            (opened)="opened.emit($event)"
          />
        }
      </div>
    } @else {
      <div
        class="grid px-4 pb-18 max-sm:grid-cols-1 max-sm:px-3"
        [class]="
          appCards()
            ? 'grid-cols-3 gap-3 pt-2 max-[1280px]:grid-cols-2'
            : 'grid-cols-[repeat(auto-fill,minmax(296px,1fr))] gap-2 pt-0.5'
        "
        [class.opacity-60]="stale()"
      >
        @for (record of records(); track record.id) {
          @if (appCards()) {
            <crisol-app-card
              [model]="model()"
              [record]="record"
              [fields]="fields()"
              [buttons]="buttons()"
              [openable]="openable()"
              (opened)="opened.emit({ recordId: record.id, recordIds: recordIds() })"
            />
          } @else {
            <crisol-kanban-card
              [model]="model()"
              [record]="record"
              [fields]="fields()"
              [buttons]="buttons()"
              [openable]="openable()"
              (opened)="opened.emit({ recordId: record.id, recordIds: recordIds() })"
            />
          }
        }
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanView {
  readonly model = input.required<string>();
  readonly domain = input.required<Domain>();
  readonly fields = input.required<CardField[]>();
  readonly records = input<ServerRecord[]>([]);
  readonly grouped = input<ReadGroupResult | null>(null);
  /** The arch's `<progressbar>` of the columns. */
  readonly progress = input<KanbanProgress | null>(null);
  /** Odoo's `o_modules_kanban` arch: the cards of apps, three to a row. */
  readonly appCards = input(false);
  readonly order = input.required<string>();
  /** The buttons and links of the arch's `<footer>`, on every card. */
  readonly buttons = input<ArchElement[]>([]);
  /** Whether clicking a card opens its record (Odoo's `can_open`). */
  readonly openable = input(true);
  readonly stale = input(false);
  readonly opened = output<RecordOpening>();

  protected readonly recordIds = computed(() => this.records().map((record) => record.id));
}
