import { Injectable, inject } from '@angular/core';
import { keepPreviousData, queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { Domain } from './types/domain';
import type { ReadGroupRequest, ReadGroupResult } from './types/readGroup';
import type {
  NameSearchResult,
  RecordValues,
  SearchReadRequest,
  SearchReadResult,
  ServerRecord,
} from './types/recordValues';

/** Record endpoints. Every query key starts with `records` and the model so a write can invalidate them all. */
@Injectable({ providedIn: 'root' })
export class RecordApi {
  private readonly client = inject(ApiClient);

  static modelKey(model: string) {
    return ['records', model] as const;
  }

  searchReadQuery(model: string, request: SearchReadRequest) {
    return queryOptions({
      queryKey: [...RecordApi.modelKey(model), 'search_read', request] as const,
      queryFn: () => this.client.post<SearchReadResult>(`/models/${model}/search_read`, request),
      placeholderData: keepPreviousData,
    });
  }

  readQuery(model: string, ids: number[], fields: string[]) {
    return queryOptions({
      queryKey: [...RecordApi.modelKey(model), 'read', ids, fields] as const,
      queryFn: async () => {
        const result = await this.client.post<{ records: ServerRecord[] }>(`/models/${model}/read`, { ids, fields });
        return result.records;
      },
    });
  }

  readGroupQuery(model: string, request: ReadGroupRequest) {
    return queryOptions({
      queryKey: [...RecordApi.modelKey(model), 'read_group', request] as const,
      queryFn: () => this.client.post<ReadGroupResult>(`/models/${model}/read_group`, request),
      placeholderData: keepPreviousData,
      retry: false,
    });
  }

  countQuery(model: string, domain: Domain) {
    return queryOptions({
      queryKey: [...RecordApi.modelKey(model), 'count', domain] as const,
      queryFn: async () => {
        const request: SearchReadRequest = { domain, fields: ['id'], limit: 1, offset: 0 };
        const result = await this.client.post<SearchReadResult>(`/models/${model}/search_read`, request);
        return result.total;
      },
    });
  }

  /** Names of records shown in breadcrumbs: their `name`, or `#id` when the model has none. */
  recordNamesQuery(records: readonly { model: string; id: number }[]) {
    return queryOptions({
      queryKey: ['records', 'names', records] as const,
      queryFn: () =>
        Promise.all(
          records.map(async ({ model, id }) => {
            const result = await this.client
              .post<{ records: ServerRecord[] }>(`/models/${model}/read`, { ids: [id], fields: ['name'] })
              .catch(() => null);
            const name = result?.records[0]?.['name'];
            return typeof name === 'string' && name !== '' ? name : `#${id}`;
          }),
        ),
    });
  }

  nameSearchQuery(model: string, query: string) {
    return queryOptions({
      queryKey: [...RecordApi.modelKey(model), 'name_search', query] as const,
      queryFn: async () => {
        const result = await this.client.post<{ results: NameSearchResult[] }>(`/models/${model}/name_search`, {
          query,
          limit: 8,
        });
        return result.results;
      },
      staleTime: 30_000,
    });
  }

  async create(model: string, values: RecordValues): Promise<number> {
    const result = await this.client.post<{ id: number }>(`/models/${model}/create`, { values });
    return result.id;
  }

  async write(model: string, ids: number[], values: RecordValues): Promise<void> {
    await this.client.post<{ ok: boolean }>(`/models/${model}/write`, { ids, values });
  }

  /**
   * What a form's computed fields become when `field` changes, nothing saved; without a field, the defaults and
   * computed values of a new record (`docs/03-api.md`).
   */
  async onchange(model: string, values: RecordValues, field: string | null): Promise<RecordValues> {
    const result = await this.client.post<{ values: RecordValues }>(`/models/${model}/onchange`, { values, field });
    return result.values;
  }

  async unlink(model: string, ids: number[]): Promise<void> {
    await this.client.post<{ ok: boolean }>(`/models/${model}/unlink`, { ids });
  }

  async call(model: string, method: string, ids: number[], methodArguments: object = {}): Promise<unknown> {
    const result = await this.client.post<{ result: unknown }>(`/models/${model}/call/${method}`, {
      ids,
      arguments: methodArguments,
    });
    return result.result;
  }
}
