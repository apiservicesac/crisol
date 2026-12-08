import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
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
  template: `
    <tr
      class="cursor-pointer bg-sunken font-semibold"
      [attr.aria-expanded]="expanded()"
      (click)="expanded.set(!expanded())"
    >
      @if (selection(); as currentSelection) {
        <td class="h-9 w-11 border-b border-line pl-3.5" (click)="$event.stopPropagation()">
          <crisol-checkbox
            [checked]="currentSelection.allSelected(recordIds())"
            [indeterminate]="!currentSelection.allSelected(recordIds()) && currentSelection.someSelected(recordIds())"
            [disabled]="recordIds().length === 0"
            [label]="group().label"
            (checkedChange)="currentSelection.setMany(recordIds(), $event)"
          />
        </td>
      }
      <td class="h-9 border-b border-line px-3" [attr.colspan]="labelSpan()">
        <span class="inline-flex items-center gap-1">
          <crisol-icon [name]="expanded() ? 'chevronDown' : 'chevronRight'" [size]="14" />
          {{ group().label }} ({{ group().count }})
        </span>
      </td>
      @for (column of trailingColumns(); track column.name) {
        <td class="h-9 border-b border-line px-3" [class.text-right]="column.numeric">
          {{ groupTotal(column) }}
        </td>
      }
      <td class="border-b border-line"></td>
    </tr>
    @if (expanded()) {
      @if (groupRecords.query.isPending()) {
        <tr>
          <td class="border-b border-line px-3 py-3" [attr.colspan]="columns().length + 2">
            <crisol-skeleton class="h-4 w-1/3" />
          </td>
        </tr>
      }
      @for (record of groupRecords.records(); track record.id) {
        @if (editedArch(record.id); as listArch) {
          <tr
            crisol-editable-row
            [model]="model()"
            [arch]="listArch"
            [fields]="fields()"
            [columns]="columns()"
            [record]="record"
            [editing]="editingState()"
            [leadingCell]="selection() !== null"
          ></tr>
        } @else {
          <tr
            crisol-list-row
            [record]="record"
            [columns]="columns()"
            [selectable]="selection() !== null"
            [selected]="selection()?.has(record.id) ?? false"
            [mutedWhen]="arch()?.attrs['decoration-muted']"
            (toggled)="selection()?.toggle(record.id, $event)"
            (opened)="open(record.id)"
          ></tr>
        }
      }
    }
  `,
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

  protected readonly expanded = signal(true);
  protected readonly groupRecords = injectGroupRecords({
    model: this.model,
    baseDomain: this.baseDomain,
    group: this.group,
    fieldNames: computed(() => this.columns().map((column) => column.name)),
    order: this.order,
    expanded: this.expanded,
  });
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
    );
  }
}
