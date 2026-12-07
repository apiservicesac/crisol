import { Injectable, inject, signal } from '@angular/core';
import { RecordApi } from '../../../core/api/recordApi';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { formFieldNames } from '../formLayout';
import { FormState } from './formState';

/** Shared by every node and widget of one form; provided by `FormView`, which keeps the signals current. */
@Injectable()
export class FormContext {
  static readonly defaultPrefix = 'default_';
  private readonly recordApi = inject(RecordApi);
  readonly state = new FormState();
  readonly model = signal('');
  readonly recordId = signal<number | null>(null);
  readonly arch = signal<ArchElement | null>(null);
  readonly fields = signal<FieldDescriptions>({});
  readonly busy = signal(false);
  /** Odoo's `edit="0"` on the form arch: every field shows read-only. */
  readonly editable = signal(true);
  /** Prefix of the input ids, unique per form (a list row edited inside a form has its own). */
  readonly idPrefix = signal('field-');
  readonly invalidFieldNames = signal<ReadonlySet<string>>(new Set());
  /** Set by the form view: saves if needed, then runs `<button type="object">` with its evaluated `context`. */
  runObjectButton: (methodName: string, methodArguments?: object) => Promise<void> = () => Promise.resolve();

  /** A widget changed a field: computed fields of the form that depend on it are recomputed by the server. */
  async fieldChanged(fieldName: string): Promise<void> {
    if (!this.triggersOnchange(fieldName)) {
      return;
    }
    try {
      const values = await this.recordApi.onchange(this.model(), this.state.serializedValues(this.fields()), fieldName);
      this.state.applyComputed(values);
    } catch {
      // Saving reports what is wrong with the values.
    }
  }

  /**
   * Starts a new record: the `default_<field>` values of the action's context are given (saved with it), and the
   * server's defaults and computed values show under them.
   */
  async startNewRecord(context: Record<string, unknown>): Promise<void> {
    this.state.defaults.set({});
    this.state.given.set(FormContext.contextDefaults(context));
    try {
      const values = await this.recordApi.onchange(this.model(), this.state.serializedValues(this.fields()), null);
      this.state.defaults.set(values);
    } catch {
      // The form still opens; saving applies the defaults.
    }
  }

  /** `default_<field>` entries of a context, as field values. */
  static contextDefaults(context: Record<string, unknown>): RecordValues {
    const values: RecordValues = {};
    for (const [key, value] of Object.entries(context)) {
      const isFieldValue =
        typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean' || value === null;
      if (key.startsWith(FormContext.defaultPrefix) && isFieldValue) {
        values[key.slice(FormContext.defaultPrefix.length)] = value;
      }
    }
    return values;
  }

  /** A writable computed field (its inverse), a field an onchange method watches, or a field a computed field of the form depends on. */
  private triggersOnchange(fieldName: string): boolean {
    const fields = this.fields();
    const changed = fields[fieldName];
    if ((changed?.depends !== undefined && !changed.readonly) || changed?.onchange === true) {
      return true;
    }
    return formFieldNames(this.arch(), fields).some((shown) =>
      (fields[shown]?.depends ?? []).some((dependency) => dependency.split('.')[0] === fieldName),
    );
  }
}
