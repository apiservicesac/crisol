import { NgTemplateOutlet } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  inject,
  input,
  output,
  signal,
  type TemplateRef,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import type { ReadGroupResult } from '../../core/api/types/readGroup';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Checkbox } from '../../design/checkbox/checkbox';
import { SortHeader, type SortDirection } from '../../design/table/sortHeader';
import { type ListColumn } from './listColumn';
import { ListColumnBuilder } from './listColumnBuilder';
import { EditableRow } from './editing/editableRow';
import { ListGroup } from './listGroup';
import type { ListEditing } from './editing/listEditing';
import { ListRow, type RowActionsContext } from './listRow';
import type { ListSelection } from './listSelection';
import { OptionalColumns } from './optionalColumns';

export interface RecordOpening {
  recordId: number;
  recordIds: number[];
}

/**
 * Desktop list: sortable columns, selection, optional columns, groups, and the totals the arch asks for. An editable
 * list (`editing`) edits its rows in place instead of opening them, and a one2many adds its lines from its own row.
 */
@Component({
  selector: 'crisol-list-view',
  imports: [Checkbox, EditableRow, ListGroup, ListRow, NgTemplateOutlet, OptionalColumns, SortHeader, TranslocoPipe],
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
  /** The checked rows; null for a list without selection (a one2many). */
  readonly selection = input<ListSelection | null>(null);
  readonly stale = input(false);
  /** In-place editing of an editable list; null opens the records instead. */
  readonly editing = input<ListEditing | null>(null);
  /** The list arch and the fields, for the widgets of an edited row. */
  readonly arch = input<ArchElement | null>(null);
  readonly fields = input<FieldDescriptions>({});
  /** The text of the row that adds a line (a one2many's "Add a line"); null shows none. */
  readonly addLineLabel = input<string | null>(null);
  /** Inside a form (a one2many, a many2many): the header does not stick and the list keeps no room below. */
  readonly embedded = input(false);
  /** The table's accessible name (the action, the field). */
  readonly label = input<string | null>(null);
  readonly addLineDisabled = input(false);
  /** What each row offers at its end. */
  readonly rowActions = input<TemplateRef<RowActionsContext> | null>(null);
  readonly opened = output<RecordOpening>();
  readonly orderChange = output<string>();
  readonly optionalToggled = output<string>();

  protected readonly groups = computed(() => this.grouped()?.groups ?? null);
  /** The records each group read, by its label: the grouped footer's amounts take their currency. */
  private readonly groupRecords = signal<ReadonlyMap<string, ServerRecord[]>>(new Map());
  protected readonly editingState = computed(() => {
    const editing = this.editing();
    if (!editing) {
      throw new Error('Only an editable list edits rows');
    }
    return editing;
  });
  protected readonly newLineAt = computed(() => {
    const editing = this.editing();
    return editing?.row() === 'new' ? editing.position : null;
  });
  protected readonly columnSpan = computed(() => this.columns().length + (this.selection() ? 2 : 1));
  protected readonly visibleIds = computed(() => this.records().map((record) => record.id));
  /** Odoo sums (or averages) only the columns whose arch asks for it with `sum` or `avg`. */
  protected readonly hasTotals = computed(() => this.columns().some((column) => column.aggregate !== null));

  protected totalOf(column: ListColumn): string {
    const grouped = this.grouped();
    const count = grouped ? grouped.totals.count : this.records().length;
    const sum = grouped
      ? grouped.totals.aggregates[column.name]
      : this.records().reduce((total, record) => total + Number(record[column.name] || 0), 0);
    const records = grouped ? [...this.groupRecords().values()].flat() : this.records();
    return this.formatter.formatAggregate(
      ListColumnBuilder.aggregatedValue(column, sum, count),
      column.presentation,
      records,
    );
  }

  protected groupLoaded(label: string, records: ServerRecord[]): void {
    this.groupRecords.update((groups) => new Map(groups).set(label, records));
  }

  protected isEdited(recordId: number): boolean {
    return this.editing()?.row() === recordId;
  }

  /** A row was clicked: edited in place in an editable list, opened otherwise. */
  protected open(recordId: number): void {
    const editing = this.editing();
    if (editing) {
      void editing.edit(recordId);
    } else {
      this.opened.emit({ recordId, recordIds: this.visibleIds() });
    }
  }

  protected addLine(): void {
    void this.editing()?.edit('new');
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
