import type { SampleModel } from '../sampleModel';

/** Tags in Odoo's colors, listed in an editable list (as Odoo's contact tags). */
export class SampleTagModel {
  static model(): SampleModel {
    const names = ['vip', 'b2b', 'distributor', 'supplier', 'export', 'new'];
    return {
      name: 'catalog.tag',
      fields: {
        name: { type: 'char', string: 'designCatalog.sample.fields.name', required: true },
        color: { type: 'integer', string: 'designCatalog.sample.fields.color' },
        active: { type: 'boolean', string: 'designCatalog.sample.fields.active' },
      },
      views: {
        list: `<list editable="bottom">
            <field name="name"/>
            <field name="color" widget="color_picker"/>
            <field name="active" widget="boolean_toggle"/>
          </list>`,
        search: '<search><field name="name"/></search>',
        form: '<form><sheet><group><field name="name"/><field name="color" widget="color_picker"/></group></sheet></form>',
      },
      records: names.map((name, index) => ({
        id: index + 1,
        name: `designCatalog.sample.tags.${name}`,
        color: [1, 10, 4, 3, 11, 9][index] ?? 0,
        active: true,
      })),
    };
  }
}
