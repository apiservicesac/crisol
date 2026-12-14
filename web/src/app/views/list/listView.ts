import { NgTemplateOutlet } from '@angular/common';
import { CdkDrag, CdkDropList, type CdkDragDrop } from '@angular/cdk/drag-drop';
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
import type { ArchElement } from '../../core/api/types/archElement';
import type { ReadGroupResult } from '../../core/api/types/readGroup';
import type { ServerRecord } from '../../core/api/types/serverRecord';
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
import { DecimalSum } from '../../core/format/decimalSum';
import { RowSequence, type SequenceChange } from './rowSequence';

export interface RecordOpening {
  recordId: number;
  recordIds: number[];
}

@Component({
  selector: 'crisol-list-view',
  imports: [
    CdkDrag,
    CdkDropList,
    Checkbox,
    EditableRow,
    ListGroup,
    ListRow,
    NgTemplateOutlet,
    OptionalColumns,
    SortHeader,
    TranslocoPipe,
  ],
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
  readonly selection = input<ListSelection | null>(null);
  readonly stale = input(false);
  readonly editing = input<ListEditing | null>(null);
  readonly arch = input<ArchElement | null>(null);
  readonly fields = input<FieldDescriptions>({});
  readonly addLineLabel = input<string | null>(null);
  readonly embedded = input(false);
  readonly label = input<string | null>(null);
  readonly addLineDisabled = input(false);
  readonly rowActions = input<TemplateRef<RowActionsContext> | null>(null);
  readonly opened = output<RecordOpening>();
  readonly orderChange = output<string>();
  readonly optionalToggled = output<string>();
  readonly resequenced = output<{ field: string; changes: SequenceChange[] }>();

  protected readonly groups = computed(() => this.grouped()?.groups ?? null);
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
  private readonly handleColumn = computed(() => this.columns().find((column) => column.handle) ?? null);
  protected readonly reorderable = computed(
    () => this.handleColumn() !== null && this.groups() === null && (this.editing()?.row() ?? null) === null,
  );
  protected readonly hasTotals = computed(() => this.columns().some((column) => column.aggregate !== null));

  protected totalOf(column: ListColumn): string {
    const grouped = this.grouped();
    const count = grouped ? grouped.totals.count : this.records().length;
    const sum = grouped
      ? grouped.totals.aggregates[column.name]
      : DecimalSum.of(this.records().map((record) => record[column.name]));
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

  protected open(recordId: number): void {
    const editing = this.editing();
    if (editing) {
      void editing.edit(recordId);
    } else {
      this.opened.emit({ recordId, recordIds: this.visibleIds() });
    }
  }

  protected dropped(event: CdkDragDrop<unknown>): void {
    const column = this.handleColumn();
    if (!column || event.previousIndex === event.currentIndex) {
      return;
    }
    const changes = RowSequence.changes(this.records(), column.name, event.previousIndex, event.currentIndex);
    if (changes.length > 0) {
      this.resequenced.emit({ field: column.name, changes });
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

  protected sortBy(fieldName: string): void {
    const direction = this.sortDirection(fieldName);
    this.orderChange.emit(direction === null ? `${fieldName} asc` : direction === 'asc' ? `${fieldName} desc` : '');
  }
}
