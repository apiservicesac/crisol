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
import type { GroupBySpec } from '../../core/api/types/groupBySpec';
import type { SearchContext } from '../../core/api/types/searchContext';
import { NumberFormatter } from '../../core/format/numberFormatter';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { AggregationArch, type ChartOrder, type ChartType } from '../aggregation/aggregationArch';
import { MeasureMenu } from '../aggregation/measureMenu';
import { Measures } from '../aggregation/measures';
import type { DrillDown } from '../search/collectionState';
import { GraphChart } from './graphChart';

@Component({
  selector: 'crisol-graph-view',
  imports: [Button, EmptyState, MeasureMenu, TranslocoPipe],
  templateUrl: './graphView.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GraphView {
  readonly model = input.required<string>();
  readonly domain = input.required<Domain>();
  readonly fields = input.required<FieldDescriptions>();
  readonly arch = input.required<ArchElement | null>();
  readonly searchGroupBy = input.required<GroupBySpec | null>();
  readonly context = input<SearchContext>({});
  readonly drilled = output<DrillDown>();

  private readonly recordApi = inject(RecordApi);
  private readonly transloco = inject(TranslocoService);
  private readonly numbers = inject(NumberFormatter);

  protected readonly frame = GraphChart.frame;
  protected readonly chartTypes: readonly { type: ChartType; icon: 'chartBar' | 'chartLine' | 'chartPie' }[] = [
    { type: 'bar', icon: 'chartBar' },
    { type: 'line', icon: 'chartLine' },
    { type: 'pie', icon: 'chartPie' },
  ];
  protected readonly groupBys = signal<string[]>([]);
  protected readonly measure = signal(Measures.count);
  protected readonly chartType = signal<ChartType>('bar');
  protected readonly order = signal<ChartOrder>(null);
  protected readonly stacked = signal(true);

  protected readonly measureChoices = computed(() =>
    Measures.choices(this.fields(), this.transloco.translate('aggregation.count')),
  );
  protected readonly measureLabel = computed(
    () => this.measureChoices().find((choice) => choice.name === this.measure())?.label ?? this.measure(),
  );
  private readonly shownGroupBys = computed(() => this.groupBys().slice(0, this.chartType() === 'pie' ? 1 : 2));

  private readonly query = injectQuery(() => {
    const request = {
      domain: this.domain(),
      groupby: this.shownGroupBys(),
      aggregates: Measures.aggregates([this.measure()]),
      context: this.context(),
    };
    return {
      queryKey: QueryKeys.recordQuery(this.model(), 'graph', request),
      queryFn: () => this.recordApi.groupCombinations(this.model(), request),
      placeholderData: keepPreviousData,
      enabled: this.model() !== '',
    };
  });

  protected readonly chart = computed(() => {
    const answer = this.query.data();
    return answer
      ? new GraphChart(answer.groups, this.shownGroupBys().length, this.measure(), this.measureLabel(), this.order())
      : null;
  });
  protected readonly loading = computed(() => this.query.isPending());
  protected readonly failed = computed(() => this.query.isError());
  protected readonly stale = computed(() => this.query.isPlaceholderData());

  constructor() {
    effect(() => {
      const layout = AggregationArch.read(this.arch(), this.fields());
      const searchGroupBy = this.searchGroupBy();
      untracked(() => {
        this.groupBys.set(searchGroupBy ? [searchGroupBy.groupBy] : [...layout.rows, ...layout.cols]);
        this.measure.set(layout.measures[0] ?? Measures.count);
        this.chartType.set(layout.chartType);
        this.order.set(layout.order);
        this.stacked.set(layout.stacked);
      });
    });
  }

  protected color(index: number): string {
    return `var(--color-chart-${(index % 8).toString()})`;
  }

  protected formatValue(value: number): string {
    return this.numbers.format(value, Measures.decimals(this.measure(), this.fields()));
  }

  protected shortLabel(label: string): string {
    return label.length > 16 ? `${label.slice(0, 15)}…` : label;
  }

  protected toggleOrder(order: 'asc' | 'desc'): void {
    this.order.update((current) => (current === order ? null : order));
  }

  protected drill(chart: GraphChart, series: number, category: number): void {
    const domain = chart.series[series]?.domains[category] ?? null;
    if (domain === null) {
      return;
    }
    const labels = [
      chart.categories[category]?.label ?? '',
      this.shownGroupBys().length > 1 ? chart.series[series]?.label : null,
    ];
    this.drilled.emit({ label: labels.filter((label) => label).join(' · '), domain });
  }
}
