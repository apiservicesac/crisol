import type { SampleModel } from '../sampleModel';

/** A wizard (an action with `target: new`): explanation text, a few fields and footer buttons. */
export class SampleWizardModel {
  static model(): SampleModel {
    return {
      name: 'catalog.wizard',
      fields: {
        partner_id: { type: 'many2one', string: 'designCatalog.sample.fields.customer', relation: 'catalog.partner' },
        reason: {
          type: 'selection',
          string: 'designCatalog.sample.fields.reason',
          required: true,
          selection: [
            ['price', 'designCatalog.sample.values.price'],
            ['delay', 'designCatalog.sample.values.delay'],
          ],
        },
        note: { type: 'text', string: 'designCatalog.sample.fields.notes' },
      },
      views: {
        form: `<form>
            <p>designCatalog.sample.wizard.text</p>
            <group>
              <field name="partner_id"/>
              <field name="reason"/>
              <field name="note"/>
            </group>
            <footer>
              <button name="action_apply" type="object" string="designCatalog.sample.buttons.apply" class="btn-primary"/>
              <button string="designCatalog.sample.buttons.discard" special="cancel"/>
            </footer>
          </form>`,
      },
      records: [],
    };
  }
}
