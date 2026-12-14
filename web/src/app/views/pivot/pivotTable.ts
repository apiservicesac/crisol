import type { Domain } from '../../core/api/types/domain';
import type { GroupCombination } from '../../core/api/types/groupCombinations';
import { Measures } from '../aggregation/measures';
import { PivotData } from './pivotData';
import type { PivotHeader } from './pivotHeader';

export interface PivotAxis {
  groupBys: readonly string[];
  collapsed: ReadonlySet<string>;
}

export interface PivotHeaderCell {
  header: PivotHeader;
  colspan: number;
  rowspan: number;
}

export interface PivotCell {
  value: number | null;
  domain: Domain | null;
}

export interface PivotRow {
  header: PivotHeader;
  cells: PivotCell[];
}

export class PivotTable {
  readonly rowRoot: PivotHeader;
  readonly columnRoot: PivotHeader;
  readonly columnLeaves: PivotHeader[];
  readonly headerRows: PivotHeaderCell[][];
  readonly rows: PivotRow[];
  private readonly cells = new Map<string, GroupCombination>();

  constructor(
    data: PivotData,
    rows: PivotAxis,
    columns: PivotAxis,
    readonly measures: readonly string[],
    totalLabel: string,
  ) {
    this.rowRoot = PivotTable.tree(data, rows, totalLabel, (depth) => [depth, 0], 0);
    this.columnRoot = PivotTable.tree(data, columns, totalLabel, (depth) => [0, depth], 0);
    for (let rowDepth = 0; rowDepth <= rows.groupBys.length; rowDepth++) {
      for (let columnDepth = 0; columnDepth <= columns.groupBys.length; columnDepth++) {
        for (const group of data.groups(rowDepth, columnDepth)) {
          const rowKey = PivotData.pathKey(group.values.slice(0, rowDepth));
          const columnKey = PivotData.pathKey(group.values.slice(rowDepth, rowDepth + columnDepth));
          this.cells.set(`${rowKey}|${columnKey}`, group);
        }
      }
    }
    this.columnLeaves = PivotTable.leaves(this.columnRoot);
    this.headerRows = this.buildHeaderRows();
    this.rows = PivotTable.visible(this.rowRoot).map((header) => ({
      header,
      cells: this.columnLeaves.flatMap((column) => this.measures.map((measure) => this.cell(header, column, measure))),
    }));
  }

  static headersAtDepth(root: PivotHeader, depth: number): PivotHeader[] {
    return root.depth === depth ? [root] : root.children.flatMap((child) => PivotTable.headersAtDepth(child, depth));
  }

  private static tree(
    data: PivotData,
    axis: PivotAxis,
    totalLabel: string,
    depths: (depth: number) => [number, number],
    offset: number,
  ): PivotHeader {
    const root: PivotHeader = {
      key: PivotData.pathKey([]),
      label: totalLabel,
      depth: 0,
      domain: [],
      children: [],
      expanded: false,
      total: false,
    };
    const byKey = new Map<string, PivotHeader>([[root.key, root]]);
    for (let depth = 1; depth <= axis.groupBys.length; depth++) {
      const [rowDepth, columnDepth] = depths(depth);
      for (const group of data.groups(rowDepth, columnDepth)) {
        const path = group.values.slice(offset, offset + depth);
        const parent = byKey.get(PivotData.pathKey(path.slice(0, -1)));
        if (!parent) {
          continue;
        }
        const header: PivotHeader = {
          key: PivotData.pathKey(path),
          label: group.labels[offset + depth - 1] ?? '',
          depth,
          domain: group.domain,
          children: [],
          expanded: false,
          total: false,
        };
        parent.children.push(header);
        byKey.set(header.key, header);
      }
    }
    for (const header of byKey.values()) {
      header.expanded =
        header.depth < axis.groupBys.length && header.children.length > 0 && !axis.collapsed.has(header.key);
    }
    return root;
  }

  private static visible(header: PivotHeader): PivotHeader[] {
    return header.expanded ? [header, ...header.children.flatMap((child) => PivotTable.visible(child))] : [header];
  }

  private static leaves(header: PivotHeader): PivotHeader[] {
    if (!header.expanded) {
      return [header];
    }
    const leaves = header.children.flatMap((child) => PivotTable.leaves(child));
    return header.depth === 0
      ? [...leaves, { ...header, depth: 1, children: [], expanded: false, total: true }]
      : leaves;
  }

  private buildHeaderRows(): PivotHeaderCell[][] {
    const deepest = Math.max(...this.columnLeaves.map((leaf) => leaf.depth));
    const rows: PivotHeaderCell[][] = Array.from({ length: deepest + 1 }, () => []);
    const visit = (header: PivotHeader): void => {
      const leafCount = header.expanded ? PivotTable.leaves(header).length : 1;
      rows[header.depth]?.push({
        header,
        colspan: leafCount * this.measures.length,
        rowspan: header.expanded ? 1 : deepest - header.depth + 1,
      });
      if (header.expanded) {
        header.children.forEach(visit);
        if (header.depth === 0) {
          const total = this.columnLeaves.at(-1);
          if (total) {
            rows[1]?.push({ header: total, colspan: this.measures.length, rowspan: deepest });
          }
        }
      }
    };
    visit(this.columnRoot);
    return rows;
  }

  private cell(row: PivotHeader, column: PivotHeader, measure: string): PivotCell {
    const group = this.cells.get(`${row.key}|${column.key}`);
    return group
      ? { value: Measures.value(measure, group.count, group.aggregates), domain: group.domain }
      : { value: null, domain: null };
  }
}
