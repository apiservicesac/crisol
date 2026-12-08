import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal } from '@angular/core';
import type { ServerRecord } from '../../core/api/types/recordValues';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import type { RecordGroup } from '../../core/api/types/readGroup';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import { Skeleton } from '../../design/skeleton/skeleton';
import { injectGroupRecords } from './groupedRecords';
import { type ListColumn } from './listColumn';
import { ListColumnBuilder } from './listColumnBuilder';
import { EditableRow } from './editing/editableRow';
import type { ListEditing } from './editing/listEditing';
import { ListRow } from './listRow';
import type { ListSelection } from './listSelection';

/** A group of a grouped list: a collapsible header with count and totals, then its rows. */
@Component({
  selector: 'tbody[crisol-list-group]',
  imports: [Checkbox, EditableRow, Icon, ListRow, Skeleton],
  templateUrl: './listGroup.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListGroup {
  protected readonly formatter = inject(FieldFormatter);
  readonly model = input.required<string>();
  readonly baseDomain = input.required<Domain>();
  readonly group = input.required<RecordGroup>();
  readonly columns = input.required<ListColumn[]>();
  readonly order = input.required<string>();
  readonly selection = input<ListSelection | null>(null);
  /** In-place editing of an editable list; null opens the records instead. */
  readonly editing = input<ListEditing | null>(null);
  readonly arch = input<ArchElement | null>(null);
  readonly fields = input<FieldDescriptions>({});
  readonly opened = output<{ recordId: number; recordIds: number[] }>();
  /** The group's records once read, for the totals of the whole list. */
  readonly loaded = output<ServerRecord[]>();

  protected readonly expanded = signal(true);
  protected readonly groupRecords = injectGroupRecords({
    model: this.model,
    baseDomain: this.baseDomain,
    group: this.group,
    fieldNames: computed(() => this.columns().map((column) => column.name)),
    order: this.order,
    expanded: this.expanded,
  });
  constructor() {
    effect(() => {
      this.loaded.emit(this.groupRecords.records());
    });
  }

  protected readonly recordIds = computed(() => this.groupRecords.records().map((record) => record.id));

  /** The group label spans the leading columns; columns the arch sums or averages show the group's value. */
  protected readonly labelSpan = computed(() => {
    const firstAggregated = this.columns().findIndex((column) => column.aggregate !== null);
    return firstAggregated === -1 ? this.columns().length : Math.max(firstAggregated, 1);
  });
  protected readonly trailingColumns = computed(() => this.columns().slice(this.labelSpan()));

  protected readonly editingState = computed(() => {
    const editing = this.editing();
    if (!editing) {
      throw new Error('Only an editable list edits rows');
    }
    return editing;
  });

  /** The list arch when this record is the row being edited. */
  protected editedArch(recordId: number): ArchElement | null {
    return this.editing()?.row() === recordId ? this.arch() : null;
  }

  protected open(recordId: number): void {
    const editing = this.editing();
    if (editing) {
      void editing.edit(recordId);
    } else {
      this.opened.emit({ recordId, recordIds: this.recordIds() });
    }
  }

  protected groupTotal(column: ListColumn): string {
    const group = this.group();
    return this.formatter.formatAggregate(
      ListColumnBuilder.aggregatedValue(column, group.aggregates[column.name], group.count),
      column.presentation,
      this.groupRecords.records(),
    );
  }
}
