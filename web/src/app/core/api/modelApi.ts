import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { SessionApi } from './sessionApi';
import { injectQuery, queryOptions } from '@tanstack/angular-query';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { MetadataCache } from '../cache/metadataCache';
import { ApiClient } from './apiClient';
import type { FieldDescriptions } from './types/fieldDescription';
import type { ViewDescription } from './types/viewDescription';
import type { ViewType } from './types/viewType';

@Injectable({ providedIn: 'root' })
export class ModelApi {
  private readonly client = inject(ApiClient);
  private readonly metadataCache = inject(MetadataCache);
  private readonly developerMode = inject(DeveloperModeStore);
  private readonly sessionApi = inject(SessionApi);
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  fieldsQuery(model: string) {
    const queryKey = QueryKeys.fields(model, this.session.data()?.user.lang ?? '');
    return queryOptions({
      queryKey,
      queryFn: () =>
        this.metadataCache.read(queryKey, () => this.client.get<FieldDescriptions>(`/models/${model}/fields`)),
      staleTime: Infinity,
    });
  }

  viewQuery(model: string, viewType: ViewType, viewXmlId: string | null = null) {
    const query = viewXmlId === null ? '' : `?view=${encodeURIComponent(viewXmlId)}`;
    const queryKey = QueryKeys.view(
      model,
      viewType,
      viewXmlId,
      this.developerMode.enabled(),
      this.session.data()?.user.lang ?? '',
    );
    return queryOptions({
      queryKey,
      queryFn: () =>
        this.metadataCache.read(queryKey, () =>
          this.client.get<ViewDescription>(`/models/${model}/views/${viewType}${query}`),
        ),
      staleTime: Infinity,
    });
  }
}
