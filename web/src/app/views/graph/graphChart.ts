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
  path: string;
  category: number;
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
  static readonly frame: GraphFrame = { width: 960, height: 360, left: 64, right: 16, top: 16, bottom: 48 };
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
    const frame = GraphChart.frame;
    const centerX = frame.width / 2;
    const centerY = (frame.height - frame.bottom + frame.top) / 2;
    const radius = (frame.height - frame.top - frame.bottom) / 2;
    let angle = -Math.PI / 2;
    return values.flatMap((value, category) => {
      if (value <= 0) {
        return [];
      }
      const sweep = (value / total) * Math.PI * 2;
      const end = angle + sweep;
      const path =
        sweep >= Math.PI * 2 - 1e-9
          ? `M ${centerX - radius} ${centerY} a ${radius} ${radius} 0 1 0 ${radius * 2} 0 a ${radius} ${radius} 0 1 0 ${-radius * 2} 0`
          : `M ${centerX} ${centerY} L ${centerX + radius * Math.cos(angle)} ${centerY + radius * Math.sin(angle)} ` +
            `A ${radius} ${radius} 0 ${sweep > Math.PI ? 1 : 0} 1 ${centerX + radius * Math.cos(end)} ${centerY + radius * Math.sin(end)} Z`;
      angle = end;
      return [{ path, category }];
    });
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
