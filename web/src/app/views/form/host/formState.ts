import { computed, signal } from '@angular/core';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { FieldValue } from '../../../core/api/types/fieldValue';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { ServerRecord } from '../../../core/api/types/serverRecord';
import type { ArchElement } from '../../../core/api/types/archElement';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { ArchElementReader } from '../../../core/arch/archElementReader';

export class FormState {
  readonly record = signal<ServerRecord | null>(null);
  readonly defaults = signal<RecordValues>({});
  readonly given = signal<RecordValues>({});
  readonly changes = signal<RecordValues>({});
  readonly validationRequested = signal(false);
  readonly serverError = signal<string | null>(null);

  readonly values = computed<RecordValues>(() => ({
    ...this.defaults(),
    ...this.given(),
    ...this.record(),
    ...this.changes(),
  }));
  readonly dirty = computed(() => Object.keys(this.changes()).length > 0);

  setValue(fieldName: string, value: FieldValue): void {
    this.changes.update((changes) => ({ ...changes, [fieldName]: value }));
    this.serverError.set(null);
  }

  isChanged(fieldName: string): boolean {
    return fieldName in this.changes();
  }

  discard(): void {
    this.changes.set({});
    this.validationRequested.set(false);
    this.serverError.set(null);
  }

  serializedChanges(fields: FieldDescriptions): RecordValues {
    return FormState.serialized(this.changes(), fields);
  }

  serializedCreation(fields: FieldDescriptions): RecordValues {
    return FormState.serialized({ ...this.given(), ...this.changes() }, fields);
  }

  private static serialized(values: RecordValues, fields: FieldDescriptions): RecordValues {
    return Object.fromEntries(
      Object.entries(values)
        .filter(([fieldName]) => {
          const field = fields[fieldName];
          return !(field?.depends !== undefined && field.readonly === true);
        })
        .map(([fieldName, value]) => {
          const many2one = fields[fieldName]?.type === 'many2one' && Array.isArray(value);
          return [fieldName, many2one ? value[0] : (value ?? false)];
        }),
    );
  }

  serializedValues(fields: FieldDescriptions): RecordValues {
    return Object.fromEntries(
      Object.entries(this.values())
        .filter(([fieldName]) => fieldName !== 'id' && fields[fieldName]?.type !== 'one2many')
        .map(([fieldName, value]) => {
          const many2one = fields[fieldName]?.type === 'many2one' && Array.isArray(value);
          return [fieldName, many2one ? value[0] : (value ?? false)];
        }),
    );
  }

  applyComputed(values: RecordValues): void {
    this.changes.update((changes) => ({ ...changes, ...values }));
  }

  missingRequiredFields(element: ArchElement, fields: FieldDescriptions): string[] {
    const values = this.values();
    if (ExpressionEvaluator.evaluateModifier(element.attrs['invisible'], values)) {
      return [];
    }
    if (element.tag === 'field') {
      const fieldName = element.attrs['name'] ?? '';
      const field = fields[fieldName];
      if (!field || field.type === 'boolean') {
        return [];
      }
      const required =
        Boolean(field.required) || ExpressionEvaluator.evaluateModifier(element.attrs['required'], values);
      const readonly =
        Boolean(field.readonly) || ExpressionEvaluator.evaluateModifier(element.attrs['readonly'], values);
      return required && !readonly && FormState.isEmpty(values[fieldName]) ? [fieldName] : [];
    }
    return ArchElementReader.children(element).flatMap((child) => this.missingRequiredFields(child, fields));
  }

  private static isEmpty(value: FieldValue | undefined): boolean {
    return (
      value === undefined ||
      value === null ||
      value === false ||
      value === '' ||
      (Array.isArray(value) && value.length === 0)
    );
  }
}
