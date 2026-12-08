import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { SessionApi } from './sessionApi';
import { injectQuery, queryOptions } from '@tanstack/angular-query';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { ApiClient } from './apiClient';
import type { FieldDescriptions } from './types/fieldDescription';
import type { ViewDescription, ViewType } from './types/viewArch';

/**
 * Model metadata: fields and views change only with a module update, so they never go stale in a session; they are
 * keyed by the user's language, so changing it reads their labels again.
 */
@Injectable({ providedIn: 'root' })
export class ModelApi {
  private readonly client = inject(ApiClient);
  private readonly developerMode = inject(DeveloperModeStore);
  private readonly sessionApi = inject(SessionApi);
  // Reads the session the guard loads; it never fetches it itself.
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  fieldsQuery(model: string) {
    return queryOptions({
      queryKey: QueryKeys.fields(model, this.session.data()?.user.lang ?? ''),
      queryFn: () => this.client.get<FieldDescriptions>(`/models/${model}/fields`),
      staleTime: Infinity,
    });
  }

  /** The primary view of a type, or the view an action names by its external identifier. */
  viewQuery(model: string, viewType: ViewType, viewXmlId: string | null = null) {
    const query = viewXmlId === null ? '' : `?view=${encodeURIComponent(viewXmlId)}`;
    return queryOptions({
      queryKey: QueryKeys.view(
        model,
        viewType,
        viewXmlId,
        this.developerMode.enabled(),
        this.session.data()?.user.lang ?? '',
      ),
      queryFn: () => this.client.get<ViewDescription>(`/models/${model}/views/${viewType}${query}`),
      staleTime: Infinity,
    });
  }
}
