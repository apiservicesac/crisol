import { Injectable, inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { QueryKeys } from '../api/queryKeys';
import { RecordApi } from '../api/recordApi';
import type { RecordValues } from '../api/types/recordValues';

/**
 * Every write of records: create, write, unlink and method calls, each followed by the refresh of what was read from
 * the model (lists, forms, breadcrumb names, tags, chatters).
 */
@Injectable({ providedIn: 'root' })
export class RecordMutations {
  private readonly recordApi = inject(RecordApi);
  private readonly queryClient = inject(QueryClient);

  async create(model: string, values: RecordValues): Promise<number> {
    const id = await this.recordApi.create(model, values);
    await this.refresh(model);
    return id;
  }

  async write(model: string, ids: number[], values: RecordValues): Promise<void> {
    await this.recordApi.write(model, ids, values);
    await this.refresh(model);
  }

  /** Deleted records are only marked stale: refetching now would read them; views refetch when they mount. */
  async unlink(model: string, ids: number[]): Promise<void> {
    await this.recordApi.unlink(model, ids);
    await this.queryClient.invalidateQueries({ queryKey: QueryKeys.records(model), refetchType: 'none' });
  }

  /** Calls a model method and answers what it returned (an action to follow, values). */
  async call(model: string, method: string, ids: number[], methodArguments: object = {}): Promise<unknown> {
    const result = await this.recordApi.call(model, method, ids, methodArguments);
    await this.refresh(model);
    return result;
  }

  /** Refetches what was read from a model's records. */
  refresh(model: string): Promise<void> {
    return this.queryClient.invalidateQueries({ queryKey: QueryKeys.records(model) });
  }
}
