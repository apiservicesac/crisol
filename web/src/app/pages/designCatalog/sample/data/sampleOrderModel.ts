import type { ServerRecord } from '../../../../core/api/types/recordValues';
import type { SampleModel } from '../sampleModel';

/**
 * Orders as Odoo's quotations show them: a header with buttons and statusbar, smart buttons, every field type in its
 * widget (monetary, dates, digits, toggles, tags, code, files) and a list of lines, grouped by state in lists and
 * kanban columns.
 */
export class SampleOrderModel {
  static readonly modelName = 'catalog.order';

  static model(): SampleModel {
    return {
      name: SampleOrderModel.modelName,
      fields: {
        name: { type: 'char', string: 'designCatalog.sample.fields.reference', required: true },
        partner_id: {
          type: 'many2one',
          string: 'designCatalog.sample.fields.customer',
          relation: 'catalog.partner',
          required: true,
        },
        user_id: { type: 'many2one', string: 'designCatalog.sample.fields.salesperson', relation: 'catalog.partner' },
        date_order: { type: 'datetime', string: 'designCatalog.sample.fields.orderDate' },
        validity_date: {
          type: 'date',
          string: 'designCatalog.sample.fields.expiration',
          help: 'designCatalog.sample.help.expiration',
        },
        state: {
          type: 'selection',
          string: 'designCatalog.sample.fields.status',
          selection: [
            ['draft', 'designCatalog.sample.values.draft'],
            ['sent', 'designCatalog.sample.values.sent'],
            ['sale', 'designCatalog.sample.values.sale'],
            ['cancel', 'designCatalog.sample.values.cancel'],
          ],
        },
        invoice_status: {
          type: 'selection',
          string: 'designCatalog.sample.fields.invoiceStatus',
          selection: [
            ['no', 'designCatalog.sample.values.nothingToInvoice'],
            ['to invoice', 'designCatalog.sample.values.toInvoice'],
            ['invoiced', 'designCatalog.sample.values.invoiced'],
          ],
        },
        priority: {
          type: 'selection',
          string: 'designCatalog.sample.fields.priority',
          selection: [
            ['0', 'designCatalog.sample.values.priorityNormal'],
            ['1', 'designCatalog.sample.values.priorityGood'],
            ['2', 'designCatalog.sample.values.priorityVeryGood'],
            ['3', 'designCatalog.sample.values.priorityExcellent'],
          ],
        },
        payment_term: {
          type: 'selection',
          string: 'designCatalog.sample.fields.paymentTerm',
          selection: [
            ['immediate', 'designCatalog.sample.values.immediate'],
            ['30', 'designCatalog.sample.values.days30'],
            ['60', 'designCatalog.sample.values.days60'],
          ],
        },
        tag_ids: { type: 'many2many', string: 'designCatalog.sample.fields.tags', relation: 'catalog.tag' },
        quantity: { type: 'integer', string: 'designCatalog.sample.fields.quantity' },
        weight: { type: 'float', string: 'designCatalog.sample.fields.weight', digits: [12, 3] },
        amount_total: {
          type: 'monetary',
          string: 'designCatalog.sample.fields.total',
          currency_field: 'currency_id',
        },
        currency_id: { type: 'many2one', string: 'designCatalog.sample.fields.currency', relation: 'res.currency' },
        is_paid: { type: 'boolean', string: 'designCatalog.sample.fields.paid' },
        is_signed: { type: 'boolean', string: 'designCatalog.sample.fields.signed' },
        color: { type: 'integer', string: 'designCatalog.sample.fields.color' },
        email: { type: 'char', string: 'designCatalog.sample.fields.email' },
        phone: { type: 'char', string: 'designCatalog.sample.fields.phone' },
        website: { type: 'char', string: 'designCatalog.sample.fields.website' },
        note: { type: 'text', string: 'designCatalog.sample.fields.terms' },
        arch: { type: 'text', string: 'designCatalog.sample.fields.arch' },
        image: { type: 'image', string: 'designCatalog.sample.fields.image' },
        contract: { type: 'binary', string: 'designCatalog.sample.fields.contract' },
        invoice_count: { type: 'integer', string: 'designCatalog.sample.fields.invoices' },
        delivery_count: { type: 'integer', string: 'designCatalog.sample.fields.deliveries' },
        payment_count: { type: 'integer', string: 'designCatalog.sample.fields.payments' },
        document_count: { type: 'integer', string: 'designCatalog.sample.fields.documents' },
        purchase_count: { type: 'integer', string: 'designCatalog.sample.fields.purchases' },
        active: { type: 'boolean', string: 'designCatalog.sample.fields.active' },
      },
      views: {
        list: `<list>
            <field name="priority" widget="priority" optional="show"/>
            <field name="name"/>
            <field name="date_order"/>
            <field name="partner_id" widget="many2one_avatar"/>
            <field name="user_id" widget="many2one_avatar" optional="show"/>
            <field name="tag_ids" widget="many2many_tags" options="{'color_field': 'color'}" optional="show"/>
            <field name="amount_total" sum="Total"/>
            <field name="is_paid" widget="boolean_toggle"/>
            <field name="state" widget="badge" decoration-info='{"op": "==", "left": {"field": "state"}, "right": {"value": "sent"}}' decoration-success='{"op": "==", "left": {"field": "state"}, "right": {"value": "sale"}}' decoration-danger='{"op": "==", "left": {"field": "state"}, "right": {"value": "cancel"}}'/>
            <field name="invoice_status" widget="badge" optional="show" decoration-warning='{"op": "==", "left": {"field": "invoice_status"}, "right": {"value": "to invoice"}}' decoration-success='{"op": "==", "left": {"field": "invoice_status"}, "right": {"value": "invoiced"}}'/>
          </list>`,
        kanban: `<kanban>
            <progressbar field="invoice_status" colors='{"invoiced": "success", "to invoice": "warning", "no": "muted"}' sum_field="amount_total"/>
            <field name="name"/>
            <field name="partner_id"/>
            <field name="amount_total"/>
            <field name="priority" widget="priority"/>
            <field name="date_order"/>
            <field name="tag_ids" widget="many2many_tags" options="{'color_field': 'color'}"/>
            <field name="state" widget="badge" decoration-info='{"op": "==", "left": {"field": "state"}, "right": {"value": "sent"}}' decoration-success='{"op": "==", "left": {"field": "state"}, "right": {"value": "sale"}}' decoration-danger='{"op": "==", "left": {"field": "state"}, "right": {"value": "cancel"}}'/>
          </kanban>`,
        search: `<search>
            <field name="name"/>
            <field name="partner_id"/>
            <filter string="designCatalog.sample.filters.quotations" name="quotations" domain='[["state", "in", ["draft", "sent"]]]'/>
            <filter string="designCatalog.sample.filters.orders" name="orders" domain='[["state", "=", "sale"]]'/>
            <group name="group_by">
              <filter name="group_state" string="designCatalog.sample.fields.status" group_by="state"/>
              <filter name="group_customer" string="designCatalog.sample.fields.customer" group_by="partner_id"/>
            </group>
          </search>`,
        form: `<form>
            <header>
              <button name="action_confirm" type="object" string="designCatalog.sample.buttons.confirm" class="btn-primary" invisible='{"op": "!=", "left": {"field": "state"}, "right": {"value": "draft"}}'/>
              <button name="action_send" type="object" string="designCatalog.sample.buttons.send"/>
              <button name="action_cancel" type="object" string="designCatalog.sample.buttons.cancel"/>
              <field name="state" widget="statusbar" statusbar_visible="draft,sent,sale"/>
            </header>
            <sheet>
              <div class="oe_button_box" name="button_box">
                <button name="action_invoices" type="object" class="oe_stat_button" icon="fa-pencil-square-o" string="designCatalog.sample.fields.invoices">
                  <field name="invoice_count" widget="statinfo"/>
                </button>
                <button name="action_deliveries" type="object" class="oe_stat_button" icon="fa-truck" string="designCatalog.sample.fields.deliveries">
                  <field name="delivery_count" widget="statinfo"/>
                </button>
                <button name="action_payments" type="object" class="oe_stat_button" icon="fa-credit-card" string="designCatalog.sample.fields.payments">
                  <field name="payment_count" widget="statinfo"/>
                </button>
                <button name="action_documents" type="object" class="oe_stat_button" icon="fa-file-text-o" string="designCatalog.sample.fields.documents">
                  <field name="document_count" widget="statinfo"/>
                </button>
                <button name="action_purchases" type="object" class="oe_stat_button" icon="fa-shopping-cart" string="designCatalog.sample.fields.purchases">
                  <field name="purchase_count" widget="statinfo"/>
                </button>
              </div>
              <widget name="web_ribbon" title="designCatalog.sample.fields.signed" bg_color="text-bg-success" invisible='{"op": "not", "operand": {"field": "is_signed"}}'/>
              <div class="oe_title"><h1><field name="name" readonly="1"/></h1></div>
              <group>
                <group>
                  <field name="partner_id"/>
                  <field name="user_id"/>
                  <field name="priority" widget="priority"/>
                  <field name="tag_ids" widget="many2many_tags" options="{'color_field': 'color'}"/>
                  <field name="email" widget="email"/>
                  <field name="phone" widget="phone"/>
                  <field name="website" widget="url"/>
                </group>
                <group>
                  <field name="date_order"/>
                  <field name="validity_date"/>
                  <field name="payment_term"/>
                  <field name="amount_total"/>
                  <field name="quantity"/>
                  <field name="weight"/>
                </group>
              </group>
              <notebook>
                <page string="designCatalog.sample.pages.other" name="other">
                  <group>
                    <group>
                      <field name="is_paid" widget="boolean_toggle"/>
                      <field name="is_signed"/>
                      <field name="color" widget="color_picker"/>
                      <field name="invoice_status" widget="radio"/>
                    </group>
                    <group>
                      <field name="image" widget="image"/>
                      <field name="contract" widget="binary"/>
                    </group>
                  </group>
                </page>
                <page string="designCatalog.sample.fields.terms" name="terms">
                  <field name="note" placeholder="designCatalog.sample.placeholders.terms"/>
                </page>
                <page string="designCatalog.sample.fields.arch" name="arch">
                  <field name="arch" widget="code" options="{'mode': 'xml'}"/>
                </page>
              </notebook>
            </sheet>
          </form>`,
      },
      records: [
        SampleOrderModel.order(1, 'S00041', [1, 'Andes Logística S.A.C.'], 'draft', 12450, ['2026-12-01 15:30:00', 1]),
        SampleOrderModel.order(2, 'S00042', [3, 'Pacífico Alimentos S.A.'], 'sent', 8320.4, ['2026-12-02 10:05:00', 2]),
        SampleOrderModel.order(3, 'S00043', [5, 'Sierra Verde Cooperativa'], 'sale', 2150, ['2026-12-03 09:12:00', 3]),
        SampleOrderModel.order(4, 'S00044', [7, 'Norte Minería Ltda.'], 'sale', 48900, ['2026-12-03 18:40:00', 4]),
        SampleOrderModel.order(5, 'S00045', [1, 'Andes Logística S.A.C.'], 'draft', 990, ['2026-12-04 11:00:00', 5]),
        SampleOrderModel.order(6, 'S00046', [3, 'Pacífico Alimentos S.A.'], 'cancel', 3100, ['2026-12-05 16:20:00', 6]),
      ],
    };
  }

  private static order(
    id: number,
    name: string,
    partner: [number, string],
    state: string,
    amount: number,
    [dateOrder, tag]: [string, number],
  ): ServerRecord {
    return {
      id,
      name,
      partner_id: partner,
      user_id: id % 2 === 0 ? [2, 'Lucía Fernández'] : [4, 'Martín Quispe'],
      date_order: dateOrder,
      validity_date: '2026-12-31',
      state,
      invoice_status: state === 'sale' ? 'to invoice' : 'no',
      payment_term: '30',
      tag_ids: [tag, (tag % 6) + 1],
      quantity: id * 12,
      weight: id * 1.255,
      amount_total: amount,
      currency_id: [1, 'PEN'],
      is_paid: state === 'sale',
      is_signed: id % 2 === 1,
      color: id,
      email: 'compras@example.com',
      phone: '+51 1 444 1200',
      website: 'https://example.com',
      note: false,
      arch: '<form>\n  <sheet>\n    <field name="name"/>\n  </sheet>\n</form>',
      image: false,
      contract: false,
      invoice_count: id % 3,
      delivery_count: 1,
      priority: String(id % 4),
      payment_count: id % 2,
      document_count: 4,
      purchase_count: 2,
      active: true,
    };
  }
}
