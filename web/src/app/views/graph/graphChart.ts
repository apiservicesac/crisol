import type { GroupCombination } from '../../core/api/types/groupCombinations';
import type { ChartOrder } from '../aggregation/aggregationArch';
import { Measures } from '../aggregation/measures';
import type { GraphCategory, GraphSeries } from './graphSeries';

export interface GraphBar {
  x: number;
  y: number;
  width: number;
  height: number;
  series: number;
  category: number;
}

export interface GraphLine {
  series: number;
  points: { x: number; y: number; category: number }[];
}

export interface GraphSlice {
  category: number;
  length: number;
  offset: number;
}

export interface GraphFrame {
  width: number;
  height: number;
  left: number;
  right: number;
  top: number;
  bottom: number;
}

export class GraphChart {
  static readonly frame: GraphFrame = { width: 960, height: 380, left: 72, right: 16, top: 24, bottom: 48 };
  static readonly circumference = 2 * Math.PI * 90;
  readonly categories: GraphCategory[];
  readonly series: GraphSeries[];

  constructor(
    groups: readonly GroupCombination[],
    groupByCount: number,
    measure: string,
    measureLabel: string,
    order: ChartOrder,
  ) {
    const categories = new Map<string, GraphCategory>();
    const series = new Map<string, GraphSeries>();
    for (const group of groups) {
      const categoryKey = JSON.stringify(group.values[0] ?? null);
      if (!categories.has(categoryKey)) {
        categories.set(categoryKey, { key: categoryKey, label: group.labels[0] ?? '' });
      }
      const seriesKey = groupByCount > 1 ? JSON.stringify(group.values[1] ?? null) : measure;
      if (!series.has(seriesKey)) {
        series.set(seriesKey, {
          key: seriesKey,
          label: groupByCount > 1 ? (group.labels[1] ?? '') : measureLabel,
          values: [],
          domains: [],
        });
      }
    }
    const categoryKeys = [...categories.keys()];
    for (const entry of series.values()) {
      entry.values = categoryKeys.map(() => 0);
      entry.domains = categoryKeys.map(() => null);
    }
    for (const group of groups) {
      const index = categoryKeys.indexOf(JSON.stringify(group.values[0] ?? null));
      const entry = series.get(groupByCount > 1 ? JSON.stringify(group.values[1] ?? null) : measure);
      if (entry && index >= 0) {
        entry.values[index] = Measures.value(measure, group.count, group.aggregates);
        entry.domains[index] = group.domain;
      }
    }
    const ordered = categoryKeys.map((_, index) => index);
    if (order) {
      const totals = ordered.map((index) =>
        [...series.values()].reduce((sum, entry) => sum + (entry.values[index] ?? 0), 0),
      );
      ordered.sort((left, right) => ((totals[left] ?? 0) - (totals[right] ?? 0)) * (order === 'asc' ? 1 : -1));
    }
    this.categories = ordered.flatMap((index) => {
      const category = categories.get(categoryKeys[index] ?? '');
      return category ? [category] : [];
    });
    this.series = [...series.values()].map((entry) => ({
      ...entry,
      values: ordered.map((index) => entry.values[index] ?? 0),
      domains: ordered.map((index) => entry.domains[index] ?? null),
    }));
  }

  static niceStep(span: number, count: number): number {
    if (span <= 0) {
      return 1;
    }
    const rough = span / count;
    const magnitude = 10 ** Math.floor(Math.log10(rough));
    const fraction = rough / magnitude;
    const nice = fraction <= 1 ? 1 : fraction <= 2 ? 2 : fraction <= 5 ? 5 : 10;
    return nice * magnitude;
  }

  ticks(stacked: boolean): number[] {
    const top = this.maximum(stacked);
    const step = GraphChart.niceStep(top, 5);
    const count = Math.max(1, Math.ceil(top / step));
    return Array.from({ length: count + 1 }, (_, index) => index * step);
  }

  y(value: number, stacked: boolean): number {
    const frame = GraphChart.frame;
    const ticks = this.ticks(stacked);
    const top = ticks.at(-1) ?? 1;
    const plot = frame.height - frame.top - frame.bottom;
    return frame.height - frame.bottom - (Math.max(0, value) / top) * plot;
  }

  bandCenter(category: number): number {
    const frame = GraphChart.frame;
    const band = (frame.width - frame.left - frame.right) / Math.max(1, this.categories.length);
    return frame.left + band * (category + 0.5);
  }

  bars(stacked: boolean): GraphBar[] {
    const frame = GraphChart.frame;
    const band = (frame.width - frame.left - frame.right) / Math.max(1, this.categories.length);
    const inner = band * 0.7;
    const bars: GraphBar[] = [];
    this.categories.forEach((_, category) => {
      const start = frame.left + band * category + (band - inner) / 2;
      let base = 0;
      this.series.forEach((entry, series) => {
        const value = Math.max(0, entry.values[category] ?? 0);
        if (stacked) {
          const top = this.y(base + value, true);
          bars.push({ x: start, y: top, width: inner, height: this.y(base, true) - top, series, category });
          base += value;
        } else {
          const width = inner / this.series.length;
          const top = this.y(value, false);
          bars.push({ x: start + width * series, y: top, width, height: this.y(0, false) - top, series, category });
        }
      });
    });
    return bars;
  }

  lines(): GraphLine[] {
    return this.series.map((entry, series) => ({
      series,
      points: entry.values.map((value, category) => ({
        x: this.bandCenter(category),
        y: this.y(value, false),
        category,
      })),
    }));
  }

  slices(): GraphSlice[] {
    const values = this.categories.map((_, category) => Math.max(0, this.series[0]?.values[category] ?? 0));
    const total = values.reduce((sum, value) => sum + value, 0);
    if (total <= 0) {
      return [];
    }
    let offset = 0;
    return values.flatMap((value, category) => {
      if (value <= 0) {
        return [];
      }
      const length = (value / total) * GraphChart.circumference;
      const slice = { category, length, offset };
      offset += length;
      return [slice];
    });
  }

  total(): number {
    return this.categories.reduce((sum, _, category) => sum + Math.max(0, this.series[0]?.values[category] ?? 0), 0);
  }

  area(line: GraphLine): string {
    const first = line.points[0];
    const last = line.points.at(-1);
    if (!first || !last) {
      return '';
    }
    const base = this.y(0, false);
    return `M${line.points.map((point) => `${point.x},${point.y}`).join('L')}L${last.x},${base}L${first.x},${base}Z`;
  }

  private maximum(stacked: boolean): number {
    const totals = this.categories.map((_, category) =>
      stacked
        ? this.series.reduce((sum, entry) => sum + Math.max(0, entry.values[category] ?? 0), 0)
        : Math.max(0, ...this.series.map((entry) => entry.values[category] ?? 0)),
    );
    return Math.max(0, ...totals);
  }
}
