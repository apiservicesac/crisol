import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, input, type TemplateRef } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FormContext } from '../host/formContext';

/**
 * Odoo's `<label for="lang"/>` followed by `<div class="o_row">` in a group: one row, the label beside the elements of
 * the div side by side (the language and its Add a language button).
 */
@Component({
  selector: 'crisol-labeled-row-node',
  imports: [NgTemplateOutlet],
  template: `
    <div class="flex flex-col py-1 md:grid md:min-h-field md:label-row md:items-start md:gap-3 md:py-0">
      <label
        class="block min-h-field py-[calc((var(--spacing-field)-1.3em)/2)] leading-[1.3] font-medium text-ink max-md:text-sm"
        [attr.for]="inputId()"
        >{{ label() }}</label
      >
      <div class="flex min-w-0 items-center gap-2">
        @for (element of elements(); track $index) {
          <div [class]="element.tag === 'field' ? 'min-w-0 flex-1' : 'shrink-0'">
            <ng-container *ngTemplateOutlet="childTemplate(); context: { $implicit: element, display: 'block' }" />
          </div>
        }
      </div>
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabeledRowNode {
  private readonly form = inject(FormContext);
  readonly labelNode = input.required<ArchElement>();
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();

  protected readonly elements = computed(() => ArchElementReader.children(this.node()));
  private readonly forField = computed(() => this.labelNode().attrs['for'] ?? '');
  protected readonly label = computed(
    () =>
      this.labelNode().attrs['string'] ??
      (ArchElementReader.text(this.labelNode()) || (this.form.fields()[this.forField()]?.string ?? '')),
  );
  protected readonly inputId = computed(() => `${this.form.idPrefix()}${this.forField()}`);

  static isLabel(element: ArchElement): boolean {
    return element.tag === 'label' && element.attrs['for'] !== undefined;
  }

  static isRow(element: ArchElement): boolean {
    return element.tag === 'div' && new ArchElementReader(element).hasClass('o_row');
  }
}
