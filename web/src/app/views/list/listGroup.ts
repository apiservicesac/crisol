import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import type { Domain } from '../../core/api/types/domain';
import type { RecordGroup } from '../../core/api/types/readGroup';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import { Skeleton } from '../../design/skeleton/skeleton';
import { injectGroupRecords } from './groupedRecords';
import { aggregatedValue, type ListColumn } from './listColumn';
import { ListRow } from './listRow';
import type { ListSelection } from './listSelection';

/** A group of a grouped list: a collapsible header with count and totals, then its rows. */
@Component({
  selector: 'tbody[crisol-list-group]',
  imports: [Checkbox, Icon, ListRow, Skeleton],
  template: `
    <tr
      class="cursor-pointer bg-sunken font-semibold"
      [attr.aria-expanded]="expanded()"
      (click)="expanded.set(!expanded())"
    >
      <td class="h-9 w-11 border-b border-line pl-3.5" (click)="$event.stopPropagation()">
        <crisol-checkbox
          [checked]="selection().allSelected(recordIds())"
          [indeterminate]="!selection().allSelected(recordIds()) && selection().someSelected(recordIds())"
          [disabled]="recordIds().length === 0"
          [label]="group().label"
          (checkedChange)="selection().setMany(recordIds(), $event)"
        />
      </td>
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
        <tr
          crisol-list-row
          [record]="record"
          [columns]="columns()"
          [selected]="selection().has(record.id)"
          (toggled)="selection().toggle(record.id, $event)"
          (opened)="opened.emit({ recordId: record.id, recordIds: recordIds() })"
        ></tr>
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
  readonly selection = input.required<ListSelection>();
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

  protected groupTotal(column: ListColumn): string {
    const group = this.group();
    return this.formatter.formatAggregate(
      aggregatedValue(column, group.aggregates[column.name], group.count),
      column.field,
    );
  }
}
