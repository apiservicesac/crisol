import { Injectable, inject, signal } from '@angular/core';
import { ActionContext } from '../../../core/actions/actionContext';
import { RecordApi } from '../../../core/api/recordApi';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ArchElement } from '../../../core/api/types/archElement';
import { FormLayoutReader } from '../formLayoutReader';
import { FormState } from './formState';
import { FieldPath } from '../../../core/arch/fieldPath';

@Injectable()
export class FormContext {
  private readonly recordApi = inject(RecordApi);
  readonly state = new FormState();
  readonly model = signal('');
  readonly recordId = signal<number | null>(null);
  readonly arch = signal<ArchElement | null>(null);
  readonly fields = signal<FieldDescriptions>({});
  readonly busy = signal(false);
  readonly editable = signal(true);
  readonly idPrefix = signal('field-');
  readonly invalidFieldNames = signal<ReadonlySet<string>>(new Set());
  readonly defaultsLoaded = signal(false);
  private onchangeSequence = 0;

  async fieldChanged(fieldName: string): Promise<void> {
    if (!this.triggersOnchange(fieldName)) {
      return;
    }
    const sequence = ++this.onchangeSequence;
    try {
      const values = await this.recordApi.onchange(this.model(), this.state.serializedValues(this.fields()), fieldName);
      // An older answer would undo edits made since.
      if (sequence === this.onchangeSequence) {
        this.state.applyComputed(values);
      }
    } catch {
      // Saving reports what is wrong with the values.
    }
  }

  async startNewRecord(context: Record<string, unknown>): Promise<void> {
    this.defaultsLoaded.set(false);
    this.state.defaults.set({});
    this.state.given.set(new ActionContext(context).defaults());
    try {
      const values = await this.recordApi.onchange(this.model(), this.state.serializedValues(this.fields()), null);
      this.state.defaults.set(values);
    } catch {
      // The form still opens; saving applies the defaults.
    }
    this.defaultsLoaded.set(true);
  }

  private triggersOnchange(fieldName: string): boolean {
    const fields = this.fields();
    const changed = fields[fieldName];
    if ((changed?.depends !== undefined && !changed.readonly) || changed?.onchange === true) {
      return true;
    }
    return FormLayoutReader.formFieldNames(this.arch(), fields).some((shown) =>
      (fields[shown]?.depends ?? []).some((dependency) => FieldPath.root(dependency) === fieldName),
    );
  }
}
