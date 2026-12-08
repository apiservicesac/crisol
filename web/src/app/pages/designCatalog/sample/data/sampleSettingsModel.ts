import type { SampleModel } from '../sampleModel';

/** A settings form (Odoo's `res.config.settings`): apps, blocks and settings with checkboxes, selects and buttons. */
export class SampleSettingsModel {
  static model(): SampleModel {
    return {
      name: 'catalog.settings',
      fields: {
        group_multi_currency: { type: 'boolean', string: 'designCatalog.sample.settings.multiCurrency' },
        module_sms: { type: 'boolean', string: 'designCatalog.sample.settings.sms' },
        group_discount: { type: 'boolean', string: 'designCatalog.sample.settings.discounts' },
        default_payment_term: {
          type: 'selection',
          string: 'designCatalog.sample.fields.paymentTerm',
          selection: [
            ['immediate', 'designCatalog.sample.values.immediate'],
            ['30', 'designCatalog.sample.values.days30'],
          ],
        },
        quotation_validity: { type: 'integer', string: 'designCatalog.sample.settings.validityDays' },
        company_name: { type: 'char', string: 'designCatalog.sample.fields.company', readonly: true },
      },
      views: {
        form: `<form string="Settings" class="oe_form_configuration" js_class="base_settings">
            <app string="designCatalog.sample.actions.settings" name="general_settings" logo="sliders-horizontal">
              <block title="designCatalog.sample.settings.companies" name="companies">
                <setting id="company_details">
                  <field name="company_name" nolabel="1" class="fw-bold"/>
                  <br/>
                  <button name="open_company" icon="oi-arrow-right" type="object" string="designCatalog.sample.settings.updateInfo" class="btn-link"/>
                </setting>
                <setting id="multi_currency" string="designCatalog.sample.settings.multiCurrency" help="designCatalog.sample.settings.multiCurrencyHelp">
                  <field name="group_multi_currency"/>
                </setting>
              </block>
              <block title="designCatalog.sample.actions.orders" name="orders">
                <setting id="discounts" string="designCatalog.sample.settings.discounts" help="designCatalog.sample.settings.discountsHelp">
                  <field name="group_discount"/>
                </setting>
                <setting id="sms" string="designCatalog.sample.settings.sms" help="designCatalog.sample.settings.smsHelp">
                  <field name="module_sms"/>
                </setting>
                <setting id="payment_term" string="designCatalog.sample.fields.paymentTerm" help="designCatalog.sample.settings.paymentTermHelp">
                  <field name="default_payment_term"/>
                </setting>
                <setting id="validity" string="designCatalog.sample.settings.validityDays" help="designCatalog.sample.settings.validityHelp">
                  <field name="quotation_validity"/>
                </setting>
              </block>
            </app>
          </form>`,
      },
      records: [],
      methods: {
        default_get: {
          group_multi_currency: true,
          module_sms: false,
          group_discount: false,
          default_payment_term: '30',
          quotation_validity: 30,
          company_name: 'Andes Logística S.A.C.',
        },
      },
    };
  }
}
