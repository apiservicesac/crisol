import { Injectable, computed, inject, signal, type Signal } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { ApiError } from '../../../core/api/apiError';
import { ModelApi } from '../../../core/api/modelApi';
import { RecordApi } from '../../../core/api/recordApi';
import type { ArchElement } from '../../../core/api/types/archElement';
import { FormLayoutReader } from '../formLayoutReader';

export interface FormRequest {
  model: Signal<string>;
  recordId: Signal<number | null>;
  viewXmlId?: Signal<string | null>;
  inlineArch?: Signal<ArchElement | null>;
}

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
  readonly ready = computed(
    () => this.fieldsQuery.isSuccess() && (this.inlineArch() !== null || this.viewQuery.isSuccess()),
  );
  readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      (this.inlineArch() === null && this.viewQuery.isPending()) ||
      (this.recordId() !== null && this.recordQuery.isPending()),
  );
  readonly setupError = computed(() => {
    const recordError = this.recordQuery.error();
    const missingRecord = recordError instanceof ApiError && recordError.isNotFound;
    return this.fieldsQuery.error() ?? this.viewQuery.error() ?? (missingRecord ? null : recordError);
  });
  readonly notFound = computed(
    () => this.recordId() !== null && this.recordQuery.isSuccess() && this.recordQuery.data().length === 0,
  );

  load(request: FormRequest): void {
    this.request.set(request);
  }

  retry(): void {
    void this.fieldsQuery.refetch();
    void this.viewQuery.refetch();
    void this.recordQuery.refetch();
  }
}
