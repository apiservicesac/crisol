import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FormContext } from '../host/formContext';
import { FieldNode } from './fieldNode';

/**
 * `<h1>` of the sheet: the name in large type. As in Odoo, the record's picture is the arch's own image field
 * (`class="oe_avatar"`), never a portrait made up for models without image.
 */
@Component({
  selector: 'crisol-title-node',
  imports: [FieldNode],
  template: `
    <h1 class="min-w-0">
      @for (element of fields(); track $index) {
        <crisol-field-node [node]="element" display="title" />
      }
    </h1>
  `,
  host: { class: 'mb-3 block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TitleNode {
  private readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();

  /** The title's fields that their `invisible` leaves shown (Odoo's two name fields, company and person). */
  protected readonly fields = computed(() =>
    ArchElementReader.fields(this.node()).filter(
      (element) => !ExpressionEvaluator.evaluateModifier(element.attrs['invisible'], this.form.state.values()),
    ),
  );
}
