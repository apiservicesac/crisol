import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import type { Favorite } from './types/favorite';
import { ApiClient } from './apiClient';
import { ServerJson } from './serverJson';
import type { Domain } from './types/domain';
import type { SearchReadResult } from './types/recordValues';

/** What saving the current search sends. */
export interface FavoriteDraft {
  name: string;
  model: string;
  actionId: number;
  domain: Domain;
  groupBy: string | null;
  isDefault: boolean;
  shared: boolean;
  userId: number;
}

/** Favorites of the search panel, stored as `ir.filters` records. */
@Injectable({ providedIn: 'root' })
export class FavoriteApi {
  static readonly model = 'ir.filters';
  private readonly client = inject(ApiClient);

  static queryKey(model: string, actionId: number) {
    return QueryKeys.recordQuery(FavoriteApi.model, 'favorites', model, actionId);
  }

  /** The user's own and shared favorites of a model, for this action or every action. */
  favoritesQuery(model: string, actionId: number, groupLabel: (fieldName: string) => string) {
    return queryOptions({
      queryKey: FavoriteApi.queryKey(model, actionId),
      queryFn: async (): Promise<Favorite[]> => {
        const result = await this.client.post<SearchReadResult>(`/models/${FavoriteApi.model}/search_read`, {
          domain: [['model_id', '=', model], '|', ['action_id', '=', actionId], ['action_id', '=', false]],
          fields: ['name', 'domain', 'context', 'is_default', 'user_ids'],
          order: 'name',
        });
        return result.records.map((record) => {
          const groupBy = FavoriteApi.groupBy(record['context']);
          const users = record['user_ids'];
          return {
            id: record.id,
            name: typeof record['name'] === 'string' ? record['name'] : `#${record.id}`,
            domain: FavoriteApi.domain(record['domain']),
            groupBy: groupBy ? { groupBy, label: groupLabel(groupBy) } : null,
            isDefault: record['is_default'] === true,
            shared: !Array.isArray(users) || users.length === 0,
          };
        });
      },
    });
  }

  async save(draft: FavoriteDraft): Promise<number> {
    const result = await this.client.post<{ id: number }>(`/models/${FavoriteApi.model}/create`, {
      values: {
        name: draft.name,
        model_id: draft.model,
        action_id: draft.actionId,
        domain: JSON.stringify(draft.domain),
        context: JSON.stringify(draft.groupBy ? { group_by: [draft.groupBy] } : {}),
        is_default: draft.isDefault,
        user_ids: draft.shared ? [] : [draft.userId],
      },
    });
    return result.id;
  }

  async remove(id: number): Promise<void> {
    await this.client.post<{ ok: boolean }>(`/models/${FavoriteApi.model}/unlink`, { ids: [id] });
  }

  private static domain(value: unknown): Domain {
    if (typeof value !== 'string') {
      return [];
    }
    try {
      const parsed: unknown = JSON.parse(value);
      return Array.isArray(parsed) ? ServerJson.trustServerJson<Domain>(parsed) : [];
    } catch {
      return [];
    }
  }

  private static groupBy(value: unknown): string | null {
    if (typeof value !== 'string') {
      return null;
    }
    try {
      const context: unknown = JSON.parse(value);
      if (typeof context === 'object' && context !== null && 'group_by' in context) {
        const groupBy: unknown = context.group_by;
        const first: unknown = Array.isArray(groupBy) ? groupBy[0] : groupBy;
        return typeof first === 'string' ? first : null;
      }
      return null;
    } catch {
      return null;
    }
  }
}
