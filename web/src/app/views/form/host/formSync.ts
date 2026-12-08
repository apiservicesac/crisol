import { Injectable, effect, inject, signal, untracked } from '@angular/core';
import { FormContext } from './formContext';
import type { FormSource } from './formSource';

/**
 * The one lifecycle of a form's values, shared by the form view, the form dialog, the settings and an edited list
 * row: what the host shows goes into its `FormContext`, another record drops the edits, the stored record shows
 * under them, a new record starts with its context's defaults and the server's, and once saving was tried the
 * missing required fields follow the edits.
 */
@Injectable()
export class FormSync {
  private readonly form = inject(FormContext);
  private readonly source = signal<FormSource | null>(null);

  constructor() {
    effect(() => {
      const source = this.source();
      if (source) {
        this.form.model.set(source.model());
        this.form.fields.set(source.fields());
        this.form.arch.set(source.arch());
        this.form.recordId.set(source.recordId());
        this.form.editable.set(source.editable?.() ?? true);
      }
    });
    effect(() => {
      this.source()?.recordId();
      untracked(() => {
        this.form.state.discard();
        this.form.state.defaults.set({});
        this.form.state.given.set({});
        this.form.invalidFieldNames.set(new Set());
      });
    });
    effect(() => {
      const record = this.source()?.record() ?? null;
      untracked(() => {
        this.form.state.record.set(record);
      });
    });
    effect(() => {
      const arch = this.form.arch();
      if (arch && this.form.state.validationRequested()) {
        const missing = this.form.state.missingRequiredFields(arch, this.form.fields());
        untracked(() => {
          this.form.invalidFieldNames.set(new Set(missing));
        });
      }
    });
    effect(() => {
      const context = this.source()?.newRecordContext() ?? null;
      if (context) {
        untracked(() => void this.form.startNewRecord(context));
      }
    });
  }

  /** Called once by the host, from its constructor. */
  follow(source: FormSource): void {
    this.source.set(source);
  }
}
