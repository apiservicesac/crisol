import { ChangeDetectionStrategy, Component, effect, inject, input, untracked } from '@angular/core';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { ScreenTrail } from '../../core/router/screenTrail';
import { FormButtonHost } from '../../views/form/host/formButtonHost';
import { FormContext } from '../../views/form/host/formContext';
import { RecordEditor } from '../../views/form/host/recordEditor';
import { FormNode } from '../../views/form/nodes/formNode';
import { SampleOrderModel } from './sample/data/sampleOrderModel';
import { SampleArchParser } from './sample/sampleArchParser';
import { SampleTranslator } from './sample/sampleTranslator';

export type FieldStatesMode = 'editable' | 'readonly' | 'invalid' | 'empty' | 'dirty';

/**
 * Every field widget of the form in one state, rendered by the real form nodes over a form context of its own: the
 * sample order's values editable, read-only, invalid (after a failed save), empty (a new record) or edited.
 */
@Component({
  selector: 'crisol-field-states',
  imports: [FormNode],
  template: `<crisol-form-node [node]="arch" />`,
  providers: [FormContext, RecordEditor, ScreenTrail, { provide: ArchButtonHost, useClass: FormButtonHost }],
  host: { class: 'block', '[attr.data-catalog-fields]': 'mode()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FieldStates {
  private static readonly archXml = `<group>
      <field name="name"/>
      <field name="partner_id"/>
      <field name="tag_ids" widget="many2many_tags" options="{'color_field': 'color'}"/>
      <field name="date_order"/>
      <field name="validity_date"/>
      <field name="payment_term"/>
      <field name="invoice_status" widget="radio" options="{'horizontal': true}"/>
      <field name="quantity"/>
      <field name="weight"/>
      <field name="amount_total"/>
      <field name="email" widget="email"/>
      <field name="phone" widget="phone"/>
      <field name="website" widget="url"/>
      <field name="is_paid" widget="boolean_toggle"/>
      <field name="is_signed"/>
      <field name="color" widget="color_picker"/>
      <field name="note"/>
      <field name="arch" widget="code" options="{'mode': 'xml'}"/>
      <field name="image" widget="image"/>
      <field name="contract" widget="binary"/>
    </group>`;

  private readonly form = inject(FormContext);
  private readonly translator = inject(SampleTranslator);
  readonly mode = input.required<FieldStatesMode>();

  protected readonly arch = this.translator.translated(SampleArchParser.parse(FieldStates.archXml));

  constructor() {
    const sample = SampleOrderModel.model();
    const fields = this.translator.translated(sample.fields);
    const record = sample.records[0] ?? { id: 1 };
    this.form.model.set(sample.name);
    this.form.fields.set(fields);
    effect(() => {
      const mode = this.mode();
      untracked(() => {
        this.show(mode, fields, record);
      });
    });
  }

  private show(mode: FieldStatesMode, fields: FieldDescriptions, record: ServerRecord): void {
    this.form.idPrefix.set(`catalog-${mode}-`);
    this.form.arch.set(this.arch);
    if (mode === 'empty' || mode === 'invalid') {
      this.form.state.defaults.set({ currency_id: [1, 'PEN'], tag_ids: [] });
    } else {
      this.form.recordId.set(record.id);
      this.form.state.record.set({ ...record, partner_id: [1, 'Andes Logística S.A.C.'] });
    }
    if (mode === 'readonly') {
      this.form.editable.set(false);
    }
    if (mode === 'invalid') {
      this.form.state.validationRequested.set(true);
      this.form.invalidFieldNames.set(new Set(Object.keys(fields)));
    }
    if (mode === 'dirty') {
      this.form.state.setValue('name', 'S00041-B');
      this.form.state.setValue('quantity', 24);
    }
  }
}
