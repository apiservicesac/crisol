import { Directive, computed, inject, input } from '@angular/core';
import type { FieldDescription } from '../../../core/api/types/fieldDescription';
import type { FieldValue } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { FormContext } from '../host/formContext';

/**
 * Where a widget sits: a labeled row of a group, the title, a block of the sheet, a cell of an edited list row, or
 * inside a sentence (a field in a `<span>` of an alert).
 */
export type WidgetDisplay = 'row' | 'title' | 'block' | 'cell' | 'inline';

/** Inputs and value access shared by every field widget; widgets read and write the form through `FormContext`. */
@Directive()
export abstract class FieldWidget {
  protected readonly form = inject(FormContext);

  readonly fieldName = input.required<string>();
  readonly field = input.required<FieldDescription>();
  readonly node = input.required<ArchElement>();
  readonly readonly = input.required<boolean>();
  readonly invalid = input.required<boolean>();
  readonly inputId = input.required<string>();
  readonly display = input.required<WidgetDisplay>();

  protected readonly value = computed(() => this.form.state.values()[this.fieldName()]);
  protected readonly changed = computed(() => this.form.state.changes()[this.fieldName()] !== undefined);
  protected readonly placeholder = computed(() => this.node().attrs['placeholder'] ?? '');

  protected setValue(value: FieldValue): void {
    this.form.state.setValue(this.fieldName(), value);
    void this.form.fieldChanged(this.fieldName());
  }

  protected inputValue(event: Event): string {
    return event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement
      ? event.target.value
      : '';
  }
}
