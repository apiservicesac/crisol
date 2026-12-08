import { Injectable, computed, inject, signal, type Signal } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { ApiError } from '../../../core/api/apiError';
import { ModelApi } from '../../../core/api/modelApi';
import { RecordApi } from '../../../core/api/recordApi';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { FormLayoutReader } from '../formLayoutReader';

/** Which form a host loads: the model, the record (null for a new one), the form view, or the arch it already has. */
export interface FormRequest {
  model: Signal<string>;
  recordId: Signal<number | null>;
  /** External identifier of the form view; null for the model's primary one. */
  viewXmlId?: Signal<string | null>;
  /** A form the arch writes inside a one2many field, shown instead of a view. */
  inlineArch?: Signal<ArchElement | null>;
}

/**
 * Loads what a form shows (the model's fields, the form arch and the record with the fields it uses) for the form
 * view and the form dialog, and tells whether it is loading, failed or found nothing.
 */
@Injectable()
export class FormLoader {
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly request = signal<FormRequest | null>(null);

  private readonly model = computed(() => this.request()?.model() ?? '');
  private readonly inlineArch = computed(() => this.request()?.inlineArch?.() ?? null);
  readonly recordId = computed(() => this.request()?.recordId() ?? null);

  private readonly fieldsQuery = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.model()),
    enabled: this.model() !== '',
    meta: { errorDisplay: 'inline' },
  }));
  private readonly viewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.model(), 'form', this.request()?.viewXmlId?.() ?? null),
    enabled: this.model() !== '' && this.inlineArch() === null,
    meta: { errorDisplay: 'inline' },
  }));

  readonly fields = computed(() => this.fieldsQuery.data() ?? {});
  readonly arch = computed(() => this.inlineArch() ?? this.viewQuery.data()?.arch ?? null);
  private readonly fieldNames = computed(() => FormLayoutReader.formFieldNames(this.arch(), this.fields()));

  private readonly recordQuery = injectQuery(() => ({
    ...this.recordApi.readQuery(this.model(), [this.recordId() ?? 0], this.fieldNames()),
    enabled: this.recordId() !== null && this.fieldNames().length > 0,
    meta: { errorDisplay: 'inline' },
  }));

  readonly record = computed(() => this.recordQuery.data()?.[0] ?? null);
  /** Fields and arch are there: a new record can start. */
  readonly ready = computed(
    () => this.fieldsQuery.isSuccess() && (this.inlineArch() !== null || this.viewQuery.isSuccess()),
  );
  readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      (this.inlineArch() === null && this.viewQuery.isPending()) ||
      (this.recordId() !== null && this.recordQuery.isPending()),
  );
  /** Why the form cannot show; a record that no longer exists is `notFound` instead. */
  readonly setupError = computed(() => {
    const recordError = this.recordQuery.error();
    const missingRecord = recordError instanceof ApiError && recordError.isNotFound;
    return this.fieldsQuery.error() ?? this.viewQuery.error() ?? (missingRecord ? null : recordError);
  });
  readonly notFound = computed(
    () => this.recordId() !== null && this.recordQuery.isSuccess() && this.recordQuery.data().length === 0,
  );

  /** Called once by the host, from its constructor. */
  load(request: FormRequest): void {
    this.request.set(request);
  }

  retry(): void {
    void this.fieldsQuery.refetch();
    void this.viewQuery.refetch();
    void this.recordQuery.refetch();
  }
}
