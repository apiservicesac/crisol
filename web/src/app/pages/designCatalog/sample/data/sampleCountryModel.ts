import type { SampleModel } from '../sampleModel';

/** The countries a contact's many2one offers. */
export class SampleCountryModel {
  static model(): SampleModel {
    return {
      name: 'catalog.country',
      fields: { name: { type: 'char', string: 'designCatalog.sample.fields.country' } },
      views: {},
      records: ['Perú', 'Chile', 'Colombia', 'Argentina', 'Bolivia', 'Ecuador', 'México', 'Uruguay'].map(
        (name, index) => ({ id: index + 1, name }),
      ),
    };
  }
}
