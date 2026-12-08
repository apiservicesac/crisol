import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { PrivilegeCatalog } from './types/privilegeCatalog';

/** The privileges of the user form (`docs/08-permissions.md`). */
@Injectable({ providedIn: 'root' })
export class PermissionApi {
  private readonly client = inject(ApiClient);

  privilegesQuery() {
    return queryOptions({
      queryKey: QueryKeys.privileges(),
      queryFn: () => this.client.get<PrivilegeCatalog>('/permissions/privileges'),
      staleTime: 60_000,
    });
  }
}
