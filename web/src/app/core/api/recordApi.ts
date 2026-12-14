import { Injectable, inject } from '@angular/core';
import { keepPreviousData, queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import { QueryKeys } from './queryKeys';
import type { Domain } from './types/domain';
import type { GroupCombinationsRequest, GroupCombinationsResult } from './types/groupCombinations';
import type { ReadGroupRequest, ReadGroupResult } from './types/readGroup';
import type { NameSearchResult } from './types/nameSearchResult';
import type { RecordValues } from './types/recordValues';
import type { SearchReadRequest } from './types/searchReadRequest';
import type { SearchReadResult } from './types/searchReadResult';
import type { ServerRecord } from './types/serverRecord';

@Injectable({ providedIn: 'root' })
export class RecordApi {
  private readonly client = inject(ApiClient);

  searchReadQuery(model: string, request: SearchReadRequest) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'search_read', request),
      queryFn: () => this.client.post<SearchReadResult>(`/models/${model}/search_read`, request),
      placeholderData: keepPreviousData,
    });
  }

  readQuery(model: string, ids: number[], fields: string[]) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'read', ids, fields),
      queryFn: () => this.read(model, ids, fields),
    });
  }

  async read(model: string, ids: number[], fields: string[]): Promise<ServerRecord[]> {
    const result = await this.client.post<{ records: ServerRecord[] }>(`/models/${model}/read`, { ids, fields });
    return result.records;
  }

  readGroupQuery(model: string, request: ReadGroupRequest) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'read_group', request),
      queryFn: () => this.client.post<ReadGroupResult>(`/models/${model}/read_group`, request),
      placeholderData: keepPreviousData,
      retry: false,
    });
  }

  groupCombinations(model: string, request: GroupCombinationsRequest): Promise<GroupCombinationsResult> {
    return this.client.post<GroupCombinationsResult>(`/models/${model}/read_group_combinations`, request);
  }

  countQuery(model: string, domain: Domain) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'count', domain),
      queryFn: async () => {
        const request: SearchReadRequest = { domain, fields: ['id'], limit: 1, offset: 0 };
        const result = await this.client.post<SearchReadResult>(`/models/${model}/search_read`, request);
        return result.total;
      },
    });
  }

  recordNameQuery(model: string, id: number) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'name', id),
      queryFn: async () => {
        const records = await this.read(model, [id], ['name']).catch(() => []);
        const name = records[0]?.['name'];
        return typeof name === 'string' && name !== '' ? name : `#${id}`;
      },
    });
  }

  nameSearchQuery(model: string, query: string, limit = 8) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'name_search', `${String(limit)}:${query}`),
      queryFn: async () => {
        const result = await this.client.post<{ results: NameSearchResult[] }>(`/models/${model}/name_search`, {
          query,
          limit,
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

  /** Creates a record and answers it read, in one round trip. */
  async createAndRead(model: string, values: RecordValues, fields: string[]): Promise<ServerRecord> {
    const result = await this.client.post<{ id: number; record: ServerRecord | null }>(`/models/${model}/create`, {
      values,
      fields,
    });
    return result.record ?? { id: result.id };
  }

  async write(model: string, ids: number[], values: RecordValues): Promise<void> {
    await this.client.post<{ ok: boolean }>(`/models/${model}/write`, { ids, values });
  }

  async onchange(model: string, values: RecordValues, field: string | null): Promise<RecordValues> {
    const result = await this.client.post<{ values: RecordValues }>(`/models/${model}/onchange`, { values, field });
    return result.values;
  }

  async copy(model: string, ids: number[], defaultValues: RecordValues = {}): Promise<number[]> {
    const result = await this.client.post<{ ids: number[] }>(`/models/${model}/copy`, { ids, default: defaultValues });
    return result.ids;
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
