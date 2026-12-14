import { Injectable, inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { FavoriteApi } from '../api/favoriteApi';
import { MenuApi } from '../api/menuApi';
import { ModelApi } from '../api/modelApi';
import type { WindowAction } from '../api/types/menuItem';
import { MenuStore } from '../menus/menuStore';
import { BrowserIdle } from '../scheduling/browserIdle';

/** Fetches, while the browser is idle, the fields, views and favorites each app opens with, so a first visit asks only its records. */
@Injectable({ providedIn: 'root' })
export class MetadataPrefetcher {
  private readonly queryClient = inject(QueryClient);
  private readonly menuApi = inject(MenuApi);
  private readonly modelApi = inject(ModelApi);
  private readonly favoriteApi = inject(FavoriteApi);
  private readonly menuStore = inject(MenuStore);
  private started = false;

  prefetchWhenIdle(): void {
    if (this.started) {
      return;
    }
    this.started = true;
    void this.prefetch();
  }

  private async prefetch(): Promise<void> {
    try {
      await this.queryClient.query(this.menuApi.navigationQuery());
    } catch {
      return;
    }
    for (const action of this.menuStore.appActions()) {
      await BrowserIdle.wait();
      await Promise.allSettled(this.prefetchesOf(action));
    }
  }

  private prefetchesOf(action: WindowAction): Promise<unknown>[] {
    const viewTypes = new Set([action.view_modes[0] ?? 'list', 'form']);
    if (action.view_modes.some((mode) => mode !== 'form')) {
      viewTypes.add('search');
    }
    return [
      this.queryClient.query(this.modelApi.fieldsQuery(action.model)),
      ...[...viewTypes].map((viewType) => this.queryClient.query(this.modelApi.viewQuery(action.model, viewType))),
      ...(viewTypes.has('search')
        ? [this.queryClient.query(this.favoriteApi.favoritesQuery(action.model, action.id))]
        : []),
    ];
  }
}
