import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { Domain } from '../../core/api/types/domain';
import type { ReadGroupResult } from '../../core/api/types/readGroup';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Checkbox } from '../../design/checkbox/checkbox';
import { SortHeader, type SortDirection } from '../../design/table/sortHeader';
import { aggregatedValue, type ListColumn } from './listColumn';
import { ListGroup } from './listGroup';
import { ListRow } from './listRow';
import type { ListSelection } from './listSelection';
import { OptionalColumns } from './optionalColumns';

export interface RecordOpening {
  recordId: number;
  recordIds: number[];
}

/** Desktop list: sortable columns, selection, optional columns, groups, and the totals the arch asks for. */
@Component({
  selector: 'crisol-list-view',
  imports: [Checkbox, ListGroup, ListRow, OptionalColumns, SortHeader, TranslocoPipe],
  templateUrl: './listView.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListView {
  private readonly formatter = inject(FieldFormatter);
  readonly model = input.required<string>();
  readonly domain = input.required<Domain>();
  readonly columns = input.required<ListColumn[]>();
  readonly optionalColumns = input.required<ListColumn[]>();
  readonly shownOptional = input.required<string[]>();
  readonly records = input<ServerRecord[]>([]);
  readonly grouped = input<ReadGroupResult | null>(null);
  readonly order = input.required<string>();
  readonly selection = input.required<ListSelection>();
  readonly stale = input(false);
  readonly opened = output<RecordOpening>();
  readonly orderChange = output<string>();
  readonly optionalToggled = output<string>();

  protected readonly groups = computed(() => this.grouped()?.groups ?? null);
  protected readonly visibleIds = computed(() => this.records().map((record) => record.id));
  /** Odoo sums (or averages) only the columns whose arch asks for it with `sum` or `avg`. */
  protected readonly hasTotals = computed(() => this.columns().some((column) => column.aggregate !== null));

  protected totalOf(column: ListColumn): string {
    const grouped = this.grouped();
    const count = grouped ? grouped.totals.count : this.records().length;
    const sum = grouped
      ? grouped.totals.aggregates[column.name]
      : this.records().reduce((total, record) => total + Number(record[column.name] || 0), 0);
    return this.formatter.formatAggregate(aggregatedValue(column, sum, count), column.field);
  }

  protected sortDirection(fieldName: string): SortDirection {
    const [orderField, direction] = this.order().split(' ');
    if (orderField !== fieldName) {
      return null;
    }
    return direction === 'desc' ? 'desc' : 'asc';
  }

  /** Ascending, then descending, then back to the default order. */
  protected sortBy(fieldName: string): void {
    const direction = this.sortDirection(fieldName);
    this.orderChange.emit(direction === null ? `${fieldName} asc` : direction === 'asc' ? `${fieldName} desc` : '');
  }
}
