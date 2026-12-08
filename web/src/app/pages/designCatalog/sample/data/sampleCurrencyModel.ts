import type { SampleModel } from '../sampleModel';

/** The currencies amounts are written in: their symbol, its side and the decimals. */
export class SampleCurrencyModel {
  static model(): SampleModel {
    return {
      name: 'res.currency',
      fields: {
        name: { type: 'char', string: 'designCatalog.sample.fields.currency' },
        symbol: { type: 'char', string: 'designCatalog.sample.fields.symbol' },
        position: { type: 'char', string: 'designCatalog.sample.fields.position' },
        decimal_places: { type: 'integer', string: 'designCatalog.sample.fields.decimals' },
      },
      views: {},
      records: [
        { id: 1, name: 'PEN', symbol: 'S/', position: 'before', decimal_places: 2 },
        { id: 2, name: 'USD', symbol: '$', position: 'before', decimal_places: 2 },
        { id: 3, name: 'EUR', symbol: '€', position: 'after', decimal_places: 2 },
      ],
    };
  }
}
