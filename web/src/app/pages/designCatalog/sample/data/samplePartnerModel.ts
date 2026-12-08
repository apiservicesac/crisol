import type { SampleModel } from '../sampleModel';
import { SampleThread } from './sampleThread';

/** Contacts as Odoo's `res.partner` shows them: the list, kanban, search and form (with chatter) of the catalog. */
export class SamplePartnerModel {
  static readonly modelName = 'catalog.partner';

  static model(): SampleModel {
    return {
      name: SamplePartnerModel.modelName,
      fields: {
        name: { type: 'char', string: 'designCatalog.sample.fields.name', required: true },
        company_type: {
          type: 'selection',
          string: 'designCatalog.sample.fields.companyType',
          selection: [
            ['person', 'designCatalog.sample.values.person'],
            ['company', 'designCatalog.sample.values.company'],
          ],
        },
        is_company: { type: 'boolean', string: 'designCatalog.sample.fields.isCompany' },
        image_128: { type: 'image', string: 'designCatalog.sample.fields.image' },
        email: { type: 'char', string: 'designCatalog.sample.fields.email' },
        phone: { type: 'char', string: 'designCatalog.sample.fields.phone' },
        website: { type: 'char', string: 'designCatalog.sample.fields.website' },
        function: { type: 'char', string: 'designCatalog.sample.fields.function' },
        vat: {
          type: 'char',
          string: 'designCatalog.sample.fields.vat',
          help: 'designCatalog.sample.help.vat',
        },
        parent_id: {
          type: 'many2one',
          string: 'designCatalog.sample.fields.company',
          relation: SamplePartnerModel.modelName,
        },
        street: { type: 'char', string: 'designCatalog.sample.fields.street' },
        city: { type: 'char', string: 'designCatalog.sample.fields.city' },
        country_id: { type: 'many2one', string: 'designCatalog.sample.fields.country', relation: 'catalog.country' },
        category_id: { type: 'many2many', string: 'designCatalog.sample.fields.tags', relation: 'catalog.tag' },
        credit_limit: {
          type: 'monetary',
          string: 'designCatalog.sample.fields.creditLimit',
          currency_field: 'currency_id',
          help: 'designCatalog.sample.help.creditLimit',
        },
        currency_id: { type: 'many2one', string: 'designCatalog.sample.fields.currency', relation: 'res.currency' },
        comment: { type: 'text', string: 'designCatalog.sample.fields.notes' },
        active: { type: 'boolean', string: 'designCatalog.sample.fields.active' },
        message_is_follower: { type: 'boolean', string: 'designCatalog.sample.fields.follower', readonly: true },
      },
      views: {
        list: `<list string="Contacts">
            <field name="image_128" widget="image"/>
            <field name="name"/>
            <field name="email" optional="show"/>
            <field name="phone" optional="show"/>
            <field name="city" optional="hide"/>
            <field name="country_id" optional="show"/>
            <field name="category_id" widget="many2many_tags" options="{'color_field': 'color'}"/>
            <field name="credit_limit" sum="Total"/>
          </list>`,
        kanban: `<kanban>
            <field name="image_128"/>
            <field name="name"/>
            <field name="email"/>
            <field name="phone"/>
            <field name="city"/>
            <field name="country_id"/>
            <field name="category_id" widget="many2many_tags" options="{'color_field': 'color'}"/>
          </kanban>`,
        search: `<search>
            <field name="name"/>
            <field name="email"/>
            <field name="category_id"/>
            <separator/>
            <filter string="designCatalog.sample.filters.persons" name="type_person" domain='[["is_company", "=", false]]'/>
            <filter string="designCatalog.sample.filters.companies" name="type_company" domain='[["is_company", "=", true]]'/>
            <separator/>
            <filter string="designCatalog.sample.filters.archived" name="inactive" domain='[["active", "=", false]]'/>
            <group name="group_by">
              <filter name="group_company" string="designCatalog.sample.fields.company" group_by="parent_id"/>
              <filter name="group_country" string="designCatalog.sample.fields.country" group_by="country_id"/>
            </group>
          </search>`,
        form: `<form>
            <sheet>
              <div class="oe_button_box" name="button_box"/>
              <field name="image_128" widget="image" class="oe_avatar"/>
              <div class="oe_title">
                <field name="company_type" widget="radio" options="{'horizontal': true}"/>
                <h1><field name="name" placeholder="designCatalog.sample.placeholders.name"/></h1>
                <field name="email" widget="email" placeholder="designCatalog.sample.fields.email"/>
                <field name="phone" widget="phone" placeholder="designCatalog.sample.fields.phone"/>
              </div>
              <group>
                <group>
                  <field name="parent_id" invisible='{"field": "is_company"}'/>
                  <field name="street" placeholder="designCatalog.sample.fields.street"/>
                  <field name="city" placeholder="designCatalog.sample.fields.city"/>
                  <field name="country_id" placeholder="designCatalog.sample.fields.country"/>
                </group>
                <group>
                  <field name="function" invisible='{"field": "is_company"}'/>
                  <field name="vat"/>
                  <field name="website" widget="url"/>
                  <field name="category_id" widget="many2many_tags" options="{'color_field': 'color'}"/>
                </group>
              </group>
              <notebook>
                <page string="designCatalog.sample.pages.sales" name="sales">
                  <group>
                    <group>
                      <field name="credit_limit"/>
                      <field name="currency_id"/>
                    </group>
                  </group>
                </page>
                <page string="designCatalog.sample.fields.notes" name="notes">
                  <field name="comment" placeholder="designCatalog.sample.placeholders.notes"/>
                </page>
              </notebook>
            </sheet>
            <chatter/>
          </form>`,
      },
      records: [
        SamplePartnerModel.partner(1, 'Andes Logística S.A.C.', true, {
          email: 'ventas@andeslogistica.example',
          phone: '+51 1 444 1200',
          city: 'Lima',
          country_id: [1, 'Perú'],
          category_id: [1, 3],
          credit_limit: 25000,
          vat: '20601234567',
          website: 'https://andeslogistica.example',
        }),
        SamplePartnerModel.partner(2, 'Lucía Fernández', false, {
          email: 'lucia.fernandez@andeslogistica.example',
          phone: '+51 987 654 321',
          city: 'Lima',
          country_id: [1, 'Perú'],
          parent_id: [1, 'Andes Logística S.A.C.'],
          function: 'Gerente de compras',
          category_id: [2],
          credit_limit: 4000,
        }),
        SamplePartnerModel.partner(3, 'Pacífico Alimentos S.A.', true, {
          email: 'contacto@pacificoalimentos.example',
          phone: '+56 2 2345 6789',
          city: 'Santiago',
          country_id: [2, 'Chile'],
          category_id: [4, 5],
          credit_limit: 18500.5,
        }),
        SamplePartnerModel.partner(4, 'Martín Quispe', false, {
          email: 'martin.quispe@example.com',
          phone: '+51 912 345 678',
          city: 'Cusco',
          country_id: [1, 'Perú'],
          category_id: [6],
          credit_limit: 0,
        }),
        SamplePartnerModel.partner(5, 'Sierra Verde Cooperativa', true, {
          email: 'info@sierraverde.example',
          city: 'Bogotá',
          country_id: [3, 'Colombia'],
          category_id: [3],
          credit_limit: 9200,
        }),
        SamplePartnerModel.partner(6, 'Valeria Rojas', false, {
          email: 'valeria.rojas@pacificoalimentos.example',
          phone: '+56 9 8765 4321',
          city: 'Valparaíso',
          country_id: [2, 'Chile'],
          parent_id: [3, 'Pacífico Alimentos S.A.'],
          function: 'Contadora',
          category_id: [1, 2],
          credit_limit: 1500,
        }),
        SamplePartnerModel.partner(7, 'Norte Minería Ltda.', true, {
          email: 'compras@norteminera.example',
          city: 'Antofagasta',
          country_id: [2, 'Chile'],
          category_id: [],
          credit_limit: 52000,
        }),
        SamplePartnerModel.partner(8, 'Diego Salazar', false, {
          email: false,
          phone: '+57 310 555 0199',
          city: 'Medellín',
          country_id: [3, 'Colombia'],
          category_id: [5],
          credit_limit: 750,
          active: true,
        }),
      ],
      methods: { mail_thread_data: SampleThread.data() },
    };
  }

  private static partner(
    id: number,
    name: string,
    isCompany: boolean,
    values: Record<string, string | number | boolean | number[] | [number, string]>,
  ): SampleModel['records'][number] {
    return {
      id,
      name,
      is_company: isCompany,
      company_type: isCompany ? 'company' : 'person',
      image_128: false,
      email: false,
      phone: false,
      website: false,
      function: false,
      vat: false,
      parent_id: false,
      street: false,
      city: false,
      country_id: false,
      category_id: [],
      credit_limit: 0,
      currency_id: [1, 'PEN'],
      comment: false,
      active: true,
      message_is_follower: true,
      ...values,
    };
  }
}
