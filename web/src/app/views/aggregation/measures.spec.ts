import { Measures } from './measures';

describe('Measures', () => {
  it('offers the count and the summable fields, never ids or references', () => {
    const choices = Measures.choices(
      {
        id: { type: 'integer', string: 'ID' },
        create_uid: { type: 'integer', string: 'Created by' },
        res_id: { type: 'integer', string: 'Related Document ID' },
        amount_total: { type: 'monetary', string: 'Total' },
        quantity: { type: 'float', string: 'Quantity' },
        notes: { type: 'float', string: 'Computed', store: false },
      },
      'Count',
    );
    expect(choices.map((choice) => choice.name)).toEqual(['__count', 'quantity', 'amount_total']);
    expect(Measures.value('amount_total', 3, { amount_total: '12.50' })).toBe(12.5);
  });
});
