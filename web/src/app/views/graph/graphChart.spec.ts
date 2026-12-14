import type { FieldValue } from '../../core/api/types/fieldValue';
import type { GroupCombination } from '../../core/api/types/groupCombinations';
import { GraphChart } from './graphChart';

function group(values: FieldValue[], labels: string[], count: number): GroupCombination {
  return {
    values,
    labels,
    count,
    aggregates: {},
    domain: [['probe', '=', labels.join('/')]],
  };
}

describe('GraphChart', () => {
  const groups = [
    group(['Lima', true], ['Lima', 'Company'], 1),
    group(['Lima', false], ['Lima', 'Person'], 2),
    group(['Cusco', true], ['Cusco', 'Company'], 4),
  ];

  it('makes one series per value of the second grouping, zero where none', () => {
    const chart = new GraphChart(groups, 2, '__count', 'Count', null);
    expect(chart.categories.map((category) => category.label)).toEqual(['Lima', 'Cusco']);
    expect(chart.series.map((series) => [series.label, series.values])).toEqual([
      ['Company', [1, 4]],
      ['Person', [2, 0]],
    ]);
    expect(chart.series[1]?.domains[1]).toBeNull();
  });

  it('orders the categories by their totals and scales the axis to nice steps', () => {
    const chart = new GraphChart(groups, 2, '__count', 'Count', 'desc');
    expect(chart.categories.map((category) => category.label)).toEqual(['Cusco', 'Lima']);
    expect(chart.ticks(true)).toEqual([0, 1, 2, 3, 4]);
    expect(GraphChart.niceStep(730, 5)).toBe(200);
  });

  it('stacks bars on each other and leaves no slice for nothing', () => {
    const chart = new GraphChart(groups, 2, '__count', 'Count', null);
    const lima = chart.bars(true).filter((bar) => bar.category === 0);
    expect(lima[1]?.y).toBeLessThan(lima[0]?.y ?? 0);
    expect(new GraphChart([group(['Lima'], ['Lima'], 0)], 1, '__count', 'Count', null).slices()).toEqual([]);
    const pie = new GraphChart(
      [group(['Lima'], ['Lima'], 1), group(['Cusco'], ['Cusco'], 3)],
      1,
      '__count',
      'Count',
      null,
    );
    const slices = pie.slices();
    expect(pie.total()).toBe(4);
    expect(slices[1]?.offset).toBeCloseTo(GraphChart.circumference / 4);
    expect(slices[1]?.length).toBeCloseTo((GraphChart.circumference * 3) / 4);
  });
});
