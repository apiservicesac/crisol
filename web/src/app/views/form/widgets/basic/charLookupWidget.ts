import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { isRecordObject, trustServerJson } from '../../../../core/api/narrow';
import { RecordApi } from '../../../../core/api/recordApi';
import { ErrorDescriber } from '../../../../core/api/errorDescriber';
import type { RecordValues } from '../../../../core/api/types/recordValues';
import { Button } from '../../../../design/button/button';
import { Input } from '../../../../design/input/input';
import { ToastStore } from '../../../../core/feedback/toastStore';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { FieldWidget } from '../fieldWidget';

/**
 * A text input with a lookup button, as Odoo's partner autocomplete on the tax ID: the button sends the text to the
 * model method `options="{'method': ...}"` names (`{"number"}` → `{"values"}`) and the values it answers fill the
 * form, unsaved. It shows while the form field `options="{'enabled_field': ...}"` names is true; its label is the
 * field's `title` (`l10n_pe`'s Look up RUC/DNI).
 */
@Component({
  selector: 'crisol-char-lookup-widget',
  imports: [Button, Input],
  template: `
    <div class="flex items-center gap-1.5">
      <input
        crisolInput
        class="min-w-0 flex-1"
        appearance="inline"
        [id]="inputId()"
        [value]="text()"
        [placeholder]="placeholder()"
        [readOnly]="readonly()"
        [invalid]="invalid()"
        [dirty]="changed()"
        [attr.aria-required]="field().required || null"
        (input)="setValue(inputValue($event))"
      />
      @if (enabled()) {
        <button
          crisol-button
          type="button"
          icon="search"
          variant="soft"
          class="shrink-0"
          [disabled]="looking() || text().trim() === ''"
          (click)="lookUp()"
        >
          {{ label() }}
        </button>
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CharLookupWidget extends FieldWidget {
  private readonly recordApi = inject(RecordApi);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  protected readonly looking = signal(false);
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
  protected readonly label = computed(() => this.node().attrs['title'] ?? '');
  protected readonly enabled = computed(() => {
    const enabledField = new ArchElementReader(this.node()).optionText('enabled_field');
    return !this.readonly() && enabledField !== null && this.form.state.values()[enabledField] === true;
  });

  protected async lookUp(): Promise<void> {
    const method = new ArchElementReader(this.node()).optionText('method');
    if (method === null) {
      return;
    }
    this.looking.set(true);
    try {
      const answer = await this.recordApi.call(this.form.model(), method, [], { number: this.text() });
      const values = isRecordObject(answer) && isRecordObject(answer['values']) ? answer['values'] : {};
      for (const [fieldName, value] of Object.entries(trustServerJson<RecordValues>(values))) {
        this.form.state.setValue(fieldName, value ?? false);
        await this.form.fieldChanged(fieldName);
      }
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      this.looking.set(false);
    }
  }
}
