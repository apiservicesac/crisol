import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import { QueryKeys } from './queryKeys';
import type { ServerActionChoice } from './types/serverActionChoice';

@Injectable({ providedIn: 'root' })
export class ServerActionApi {
  static readonly model = 'ir.actions.server';
  private readonly client = inject(ApiClient);

  serverActionsQuery(model: string, viewType: string) {
    return queryOptions({
      queryKey: QueryKeys.serverActions(model, viewType),
      queryFn: () =>
        this.client.get<ServerActionChoice[]>(
          `/server-actions?model=${encodeURIComponent(model)}&view_type=${encodeURIComponent(viewType)}`,
        ),
      staleTime: 60_000,
    });
  }
}
