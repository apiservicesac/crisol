import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import { AggregationArch } from './aggregationArch';

describe('AggregationArch', () => {
  const fields: FieldDescriptions = {
    user_id: { type: 'many2one', string: 'Assigned to' },
    date_deadline: { type: 'date', string: 'Due Date' },
    amount: { type: 'monetary', string: 'Amount' },
  };

  it('reads rows, columns, measures and the chart options', () => {
    const layout = AggregationArch.read(
      {
        tag: 'graph',
        attrs: { type: 'line', order: 'desc', stacked: '0' },
        children: [
          { tag: 'field', attrs: { name: 'user_id' }, children: [] },
          { tag: 'field', attrs: { name: 'date_deadline', type: 'col', interval: 'month' }, children: [] },
          { tag: 'field', attrs: { name: 'amount', type: 'measure' }, children: [] },
          { tag: 'field', attrs: { name: 'missing' }, children: [] },
        ],
      },
      fields,
    );
    expect(layout).toEqual({
      rows: ['user_id'],
      cols: ['date_deadline:month'],
      measures: ['amount'],
      chartType: 'line',
      stacked: false,
      order: 'desc',
    });
  });

  it('counts records when nothing is declared', () => {
    expect(AggregationArch.read(null, fields).measures).toEqual(['__count']);
  });
});
