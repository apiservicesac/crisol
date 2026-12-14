import { Injectable, inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { QueryKeys } from '../api/queryKeys';
import { ServerJson } from '../api/serverJson';
import type { SessionInfo } from '../api/types/sessionInfo';
import { MetadataStore } from './metadataStore';

/**
 * Fields, views, menus and favorites kept between visits under the session's metadata version: the server changes the
 * version whenever any of them changes, so what is kept is never stale. A query asked again (after a change made here)
 * goes to the server and replaces what is kept.
 */
@Injectable({ providedIn: 'root' })
export class MetadataCache {
  private readonly queryClient = inject(QueryClient);
  private readonly store = inject(MetadataStore);
  private keptVersion: string | null = null;

  async read<Result>(queryKey: readonly unknown[], fetch: () => Promise<Result>): Promise<Result> {
    const version = this.queryClient.getQueryData<SessionInfo>(QueryKeys.session())?.metadata_version;
    if (version === undefined) {
      return fetch();
    }
    const key = JSON.stringify(queryKey);
    const askedAgain = (this.queryClient.getQueryState(queryKey)?.dataUpdatedAt ?? 0) > 0;
    if (!askedAgain) {
      const kept = await this.store.get(version, key);
      if (kept !== undefined) {
        return ServerJson.trustServerJson<Result>(kept);
      }
    }
    const fetched = await fetch();
    void this.keep(version, key, fetched);
    return fetched;
  }

  private async keep(version: string, key: string, value: unknown): Promise<void> {
    if (this.keptVersion !== version) {
      this.keptVersion = version;
      await this.store.keepOnly(version);
    }
    await this.store.put(version, key, value);
  }
}
