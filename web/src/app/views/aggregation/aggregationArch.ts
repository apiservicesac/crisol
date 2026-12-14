import type { ArchElement } from '../../core/api/types/archElement';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { Measures } from './measures';

export type ChartType = 'bar' | 'line' | 'pie';
export type ChartOrder = 'asc' | 'desc' | null;

export interface AggregationLayout {
  rows: string[];
  cols: string[];
  measures: string[];
  chartType: ChartType;
  stacked: boolean;
  order: ChartOrder;
}

export class AggregationArch {
  private static readonly chartTypes: readonly ChartType[] = ['bar', 'line', 'pie'];

  static read(arch: ArchElement | null, fields: FieldDescriptions): AggregationLayout {
    const layout: AggregationLayout = {
      rows: [],
      cols: [],
      measures: [],
      chartType: 'bar',
      stacked: true,
      order: null,
    };
    if (!arch) {
      return { ...layout, measures: [Measures.count] };
    }
    for (const child of ArchElementReader.fields(arch)) {
      const name = child.attrs['name'];
      if (!name || !fields[name]) {
        continue;
      }
      const interval = child.attrs['interval'];
      const groupBy = interval ? `${name}:${interval}` : name;
      const role = child.attrs['type'];
      if (role === 'measure') {
        layout.measures.push(name);
      } else if (role === 'col') {
        layout.cols.push(groupBy);
      } else if (role !== 'invisible') {
        layout.rows.push(groupBy);
      }
    }
    const reader = new ArchElementReader(arch);
    const chartType = reader.attribute('type');
    const order = reader.attribute('order');
    return {
      ...layout,
      measures: layout.measures.length > 0 ? layout.measures : [Measures.count],
      chartType: AggregationArch.chartTypes.find((type) => type === chartType) ?? 'bar',
      stacked: !reader.isFalse('stacked'),
      order: order === 'asc' || order === 'desc' ? order : null,
    };
  }
}
