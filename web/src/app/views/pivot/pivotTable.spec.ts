import type { FieldValue } from '../../core/api/types/fieldValue';
import type { GroupCombination } from '../../core/api/types/groupCombinations';
import { PivotData } from './pivotData';
import { PivotTable } from './pivotTable';

function group(values: FieldValue[], labels: string[], count: number): GroupCombination {
  return {
    values,
    labels,
    count,
    aggregates: { amount: count * 10 },
    domain: [['probe', '=', labels.join('/')]],
  };
}

const answers = new Map<string, GroupCombination[]>([
  [PivotData.key(0, 0), [group([], [], 9)]],
  [PivotData.key(1, 0), [group(['Lima'], ['Lima'], 3), group(['Cusco'], ['Cusco'], 6)]],
  [PivotData.key(0, 1), [group([true], ['Company'], 5), group([false], ['Person'], 4)]],
  [
    PivotData.key(1, 1),
    [
      group(['Lima', true], ['Lima', 'Company'], 1),
      group(['Lima', false], ['Lima', 'Person'], 2),
      group(['Cusco', true], ['Cusco', 'Company'], 4),
      group(['Cusco', false], ['Cusco', 'Person'], 2),
    ],
  ],
]);

describe('PivotTable', () => {
  const data = new PivotData(answers);

  it('lays out expanded rows and columns with a total column last', () => {
    const table = new PivotTable(
      data,
      { groupBys: ['city'], collapsed: new Set() },
      { groupBys: ['is_company'], collapsed: new Set() },
      ['__count'],
      'Total',
    );
    expect(table.rows.map((row) => row.header.label)).toEqual(['Total', 'Lima', 'Cusco']);
    expect(table.columnLeaves.map((leaf) => leaf.label)).toEqual(['Company', 'Person', 'Total']);
    expect(table.rows.map((row) => row.cells.map((cell) => cell.value))).toEqual([
      [5, 4, 9],
      [1, 2, 3],
      [4, 2, 6],
    ]);
    expect(table.headerRows.map((row) => row.map((cell) => [cell.header.label, cell.colspan, cell.rowspan]))).toEqual([
      [['Total', 3, 1]],
      [
        ['Company', 1, 1],
        ['Person', 1, 1],
        ['Total', 1, 1],
      ],
    ]);
    expect(table.rows[1]?.cells[1]?.domain).toEqual([['probe', '=', 'Lima/Person']]);
  });

  it('collapses headers and repeats the cells per measure', () => {
    const table = new PivotTable(
      data,
      { groupBys: ['city'], collapsed: new Set([PivotData.pathKey([])]) },
      { groupBys: ['is_company'], collapsed: new Set([PivotData.pathKey([])]) },
      ['__count', 'amount'],
      'Total',
    );
    expect(table.rows.map((row) => row.header.label)).toEqual(['Total']);
    expect(table.rows[0]?.cells.map((cell) => cell.value)).toEqual([9, 90]);
    expect(table.headerRows).toEqual([[{ header: table.columnRoot, colspan: 2, rowspan: 1 }]]);
  });

  it('finds the headers of one depth', () => {
    const table = new PivotTable(
      data,
      { groupBys: ['city'], collapsed: new Set() },
      { groupBys: [], collapsed: new Set() },
      ['__count'],
      'Total',
    );
    expect(PivotTable.headersAtDepth(table.rowRoot, 1).map((header) => header.label)).toEqual(['Lima', 'Cusco']);
    expect(table.columnLeaves.map((leaf) => leaf.label)).toEqual(['Total']);
  });
});
