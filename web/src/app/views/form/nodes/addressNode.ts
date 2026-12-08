import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { FieldPresentation } from '../../../core/format/fieldPresentation';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FormContext } from '../host/formContext';
import { FieldNode } from './fieldNode';

/**
 * The address block in a group: the label of `<span class="o_td_label">` (or `<label string>`) beside the fields of
 * `<div class="o_address_format">`, one per line except city, state and zip, which share a line in the order the
 * server arranged them after the company's country (`docs/03-api.md`). When the block is too narrow for three, they
 * wrap two per line.
 */
@Component({
  selector: 'crisol-address-node',
  imports: [FieldNode],
  template: `
    <div class="flex flex-col py-1 md:grid md:min-h-field md:label-row md:items-start md:gap-3 md:py-0">
      <span
        class="block min-h-field py-[calc((var(--spacing-field)-1.3em)/2)] leading-[1.3] font-medium max-md:text-sm"
        >{{ label() }}</span
      >
      <div class="@container flex min-w-0 flex-col gap-0.5">
        @for (line of lines(); track $index) {
          <div
            class="grid grid-cols-1 gap-x-2.5 gap-y-0.5"
            [class]="
              line.length === 3
                ? 'grid-cols-2 @min-[340px]:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)_minmax(0,0.9fr)]'
                : '@min-[340px]:grid-cols-[repeat(var(--address-columns),minmax(0,1fr))]'
            "
            [style.--address-columns]="line.length"
          >
            @for (element of line; track $index) {
              <crisol-field-node [node]="element" />
            }
          </div>
        }
      </div>
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AddressNode {
  static readonly sharedLineFields: ReadonlySet<string> = new Set(['city', 'state_id', 'state', 'zip']);

  private readonly form = inject(FormContext);
  private readonly formatter = inject(FieldFormatter);
  readonly labelNode = input.required<ArchElement>();
  readonly node = input.required<ArchElement>();

  /** The visible parts of the label: texts, and field values such as Odoo's `type_address_label`. */
  protected readonly label = computed(() => {
    const values = this.form.state.values();
    const string = this.labelNode().attrs['string'];
    if (string !== undefined) {
      return string;
    }
    return this.labelNode()
      .children.map((child) => {
        if (!ArchElementReader.isElement(child)) {
          return child.text.trim();
        }
        if (ExpressionEvaluator.evaluateModifier(child.attrs['invisible'], values)) {
          return '';
        }
        if (child.tag !== 'field') {
          return ArchElementReader.text(child);
        }
        const field = this.form.fields()[child.attrs['name'] ?? ''];
        return field
          ? this.formatter.format(values[child.attrs['name'] ?? ''], FieldPresentation.of(child, field), values)
          : '';
      })
      .filter((part) => part !== '')
      .join(' ');
  });

  protected readonly lines = computed(() => {
    const values = this.form.state.values();
    const lines: ArchElement[][] = [];
    for (const element of ArchElementReader.fields(this.node())) {
      if (ExpressionEvaluator.evaluateModifier(element.attrs['invisible'], values)) {
        continue;
      }
      const shared = AddressNode.sharedLineFields.has(element.attrs['name'] ?? '');
      const previous = lines.at(-1);
      const previousShared =
        previous !== undefined && AddressNode.sharedLineFields.has(previous[0]?.attrs['name'] ?? '');
      if (shared && previousShared) {
        previous.push(element);
      } else {
        lines.push([element]);
      }
    }
    return lines;
  });

  static isLabel(element: ArchElement): boolean {
    return element.tag === 'label' || (element.tag === 'span' && new ArchElementReader(element).hasClass('o_td_label'));
  }

  static isAddress(element: ArchElement): boolean {
    return element.tag === 'div' && new ArchElementReader(element).hasClass('o_address_format');
  }
}
