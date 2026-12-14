import { Injectable, inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { QueryKeys } from '../api/queryKeys';
import { RecordApi } from '../api/recordApi';
import type { RecordValues } from '../api/types/recordValues';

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

  async copy(model: string, ids: number[]): Promise<number[]> {
    const copies = await this.recordApi.copy(model, ids);
    await this.refresh(model);
    return copies;
  }

  async unlink(model: string, ids: number[]): Promise<void> {
    await this.recordApi.unlink(model, ids);
    await this.queryClient.invalidateQueries({ queryKey: QueryKeys.records(model), refetchType: 'none' });
  }

  async call(model: string, method: string, ids: number[], methodArguments: object = {}): Promise<unknown> {
    const result = await this.recordApi.call(model, method, ids, methodArguments);
    await this.refresh(model);
    return result;
  }

  async resequence(model: string, field: string, changes: readonly { id: number; sequence: number }[]): Promise<void> {
    for (const change of changes) {
      await this.recordApi.write(model, [change.id], { [field]: change.sequence });
    }
    await this.refresh(model);
  }

  refresh(model: string): Promise<void> {
    return this.queryClient.invalidateQueries({ queryKey: QueryKeys.records(model) });
  }
}
