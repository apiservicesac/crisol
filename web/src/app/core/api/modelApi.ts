import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { ApiClient } from './apiClient';
import type { FieldDescriptions } from './types/fieldDescription';
import type { ViewDescription, ViewType } from './types/viewArch';

/** Model metadata: fields and views change only with a module update, so they never go stale in a session. */
@Injectable({ providedIn: 'root' })
export class ModelApi {
  private readonly client = inject(ApiClient);
  private readonly developerMode = inject(DeveloperModeStore);

  fieldsQuery(model: string) {
    return queryOptions({
      queryKey: QueryKeys.fields(model),
      queryFn: () => this.client.get<FieldDescriptions>(`/models/${model}/fields`),
      staleTime: Infinity,
    });
  }

  /** The primary view of a type, or the view an action names by its external identifier. */
  viewQuery(model: string, viewType: ViewType, viewXmlId: string | null = null) {
    const query = viewXmlId === null ? '' : `?view=${encodeURIComponent(viewXmlId)}`;
    return queryOptions({
      queryKey: QueryKeys.view(model, viewType, viewXmlId, this.developerMode.enabled()),
      queryFn: () => this.client.get<ViewDescription>(`/models/${model}/views/${viewType}${query}`),
      staleTime: Infinity,
    });
  }
}
