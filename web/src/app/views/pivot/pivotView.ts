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
import { QueryKeys } from '../../core/api/queryKeys';
import { RecordApi } from '../../core/api/recordApi';
import type { ArchElement } from '../../core/api/types/archElement';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { GroupCombination } from '../../core/api/types/groupCombinations';
import type { GroupBySpec } from '../../core/api/types/groupBySpec';
import type { SearchContext } from '../../core/api/types/searchContext';
import { NumberFormatter } from '../../core/format/numberFormatter';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { AggregationArch } from '../aggregation/aggregationArch';
import { MeasureMenu } from '../aggregation/measureMenu';
import { Measures } from '../aggregation/measures';
import type { DrillDown } from '../search/collectionState';
import { PivotData } from './pivotData';
import type { PivotHeader } from './pivotHeader';
import { PivotHeaderButton, type GroupableField } from './pivotHeaderButton';
import { PivotTable, type PivotCell } from './pivotTable';

type PivotAxisName = 'rows' | 'columns';

@Component({
  selector: 'crisol-pivot-view',
  imports: [Button, EmptyState, MeasureMenu, PivotHeaderButton, TranslocoPipe],
  templateUrl: './pivotView.html',
  host: { class: 'block min-h-full border-t border-line bg-surface' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PivotView {
  readonly model = input.required<string>();
  readonly domain = input.required<Domain>();
  readonly fields = input.required<FieldDescriptions>();
  readonly arch = input.required<ArchElement | null>();
  readonly searchGroupBy = input.required<GroupBySpec | null>();
  readonly groupableFields = input.required<GroupableField[]>();
  readonly context = input<SearchContext>({});
  readonly drilled = output<DrillDown>();

  private readonly recordApi = inject(RecordApi);
  private readonly transloco = inject(TranslocoService);
  private readonly numbers = inject(NumberFormatter);

  protected readonly rowGroupBys = signal<string[]>([]);
  protected readonly columnGroupBys = signal<string[]>([]);
  protected readonly measures = signal<string[]>([Measures.count]);
  private readonly collapsedRows = signal<ReadonlySet<string>>(new Set());
  private readonly collapsedColumns = signal<ReadonlySet<string>>(new Set());

  protected readonly measureChoices = computed(() =>
    Measures.choices(this.fields(), this.transloco.translate('aggregation.count')),
  );

  private readonly query = injectQuery(() => {
    const request = {
      domain: this.domain(),
      rows: this.rowGroupBys(),
      columns: this.columnGroupBys(),
      aggregates: Measures.aggregates(this.measures()),
      context: this.context(),
    };
    return {
      queryKey: QueryKeys.recordQuery(this.model(), 'pivot', request),
      queryFn: () => this.load(request.domain, request.rows, request.columns, request.aggregates, request.context),
      placeholderData: keepPreviousData,
      enabled: this.model() !== '',
    };
  });

  protected readonly table = computed(() => {
    const answers = this.query.data();
    return answers
      ? new PivotTable(
          new PivotData(answers),
          { groupBys: this.rowGroupBys(), collapsed: this.collapsedRows() },
          { groupBys: this.columnGroupBys(), collapsed: this.collapsedColumns() },
          this.measures(),
          this.transloco.translate('aggregation.total'),
        )
      : null;
  });
  protected readonly loading = computed(() => this.query.isPending());
  protected readonly stale = computed(() => this.query.isPlaceholderData());
  protected readonly failed = computed(() => this.query.isError());

  constructor() {
    effect(() => {
      const layout = AggregationArch.read(this.arch(), this.fields());
      const searchGroupBy = this.searchGroupBy();
      untracked(() => {
        this.rowGroupBys.set(searchGroupBy ? [searchGroupBy.groupBy] : layout.rows);
        this.columnGroupBys.set(layout.cols);
        this.measures.set(layout.measures);
        this.collapsedRows.set(new Set());
        this.collapsedColumns.set(new Set());
      });
    });
  }

  protected measureLabel(measure: string): string {
    return this.measureChoices().find((choice) => choice.name === measure)?.label ?? measure;
  }

  protected format(cell: PivotCell, measureIndex: number): string {
    const measure = this.measures()[measureIndex % this.measures().length] ?? Measures.count;
    return cell.value === null ? '' : this.numbers.format(cell.value, Measures.decimals(measure, this.fields()));
  }

  protected isTotalColumn(cellIndex: number): boolean {
    const leaf = this.table()?.columnLeaves[Math.floor(cellIndex / Math.max(1, this.measures().length))];
    return leaf?.total ?? false;
  }

  protected toggleMeasure(measure: string): void {
    this.measures.update((measures) => {
      if (!measures.includes(measure)) {
        return [...measures, measure];
      }
      return measures.length > 1 ? measures.filter((name) => name !== measure) : measures;
    });
  }

  protected toggle(axis: PivotAxisName, header: PivotHeader): void {
    const collapsed = axis === 'rows' ? this.collapsedRows : this.collapsedColumns;
    collapsed.update((keys) => {
      const next = new Set(keys);
      if (header.expanded) {
        next.add(header.key);
      } else {
        next.delete(header.key);
      }
      return next;
    });
  }

  protected group(axis: PivotAxisName, header: PivotHeader, groupBy: string): void {
    const table = this.table();
    if (!table) {
      return;
    }
    const root = axis === 'rows' ? table.rowRoot : table.columnRoot;
    const groupBys = axis === 'rows' ? this.rowGroupBys : this.columnGroupBys;
    const collapsed = axis === 'rows' ? this.collapsedRows : this.collapsedColumns;
    const siblings = PivotTable.headersAtDepth(root, header.depth).filter((other) => other.key !== header.key);
    groupBys.update((current) => [...current.slice(0, header.depth), groupBy]);
    collapsed.update((keys) => {
      const next = new Set(keys);
      next.delete(header.key);
      siblings.forEach((sibling) => next.add(sibling.key));
      return next;
    });
  }

  protected swapAxes(): void {
    const rows = this.rowGroupBys();
    const collapsedRows = this.collapsedRows();
    this.rowGroupBys.set(this.columnGroupBys());
    this.collapsedRows.set(this.collapsedColumns());
    this.columnGroupBys.set(rows);
    this.collapsedColumns.set(collapsedRows);
  }

  protected expandAll(): void {
    this.collapsedRows.set(new Set());
    this.collapsedColumns.set(new Set());
  }

  protected drill(row: PivotHeader, cell: PivotCell): void {
    if (cell.domain === null) {
      return;
    }
    this.drilled.emit({
      label: row.depth === 0 ? this.transloco.translate('aggregation.total') : row.label,
      domain: cell.domain,
    });
  }

  private async load(
    domain: Domain,
    rows: readonly string[],
    columns: readonly string[],
    aggregates: string[],
    context: SearchContext,
  ): Promise<Map<string, readonly GroupCombination[]>> {
    const requests: Promise<[string, readonly GroupCombination[]]>[] = [];
    for (let rowDepth = 0; rowDepth <= rows.length; rowDepth++) {
      for (let columnDepth = 0; columnDepth <= columns.length; columnDepth++) {
        const groupby = [...rows.slice(0, rowDepth), ...columns.slice(0, columnDepth)];
        requests.push(
          this.recordApi
            .groupCombinations(this.model(), { domain, groupby, aggregates, context })
            .then((answer) => [PivotData.key(rowDepth, columnDepth), answer.groups]),
        );
      }
    }
    return new Map(await Promise.all(requests));
  }
}
