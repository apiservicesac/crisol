import { Injectable, computed, effect, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { FavoriteApi } from '../../core/api/favoriteApi';
import type { Favorite } from '../../core/api/types/favorite';
import type { FavoriteChoice } from '../../core/api/types/favoriteChoice';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ToastStore } from '../../core/feedback/toastStore';
import { SessionStore } from '../../core/session/sessionStore';
import { CollectionController } from '../collection/collectionController';

@Injectable()
export class FavoritesController {
  private readonly collection = inject(CollectionController);
  private readonly favoriteApi = inject(FavoriteApi);
  private readonly queryClient = inject(QueryClient);
  private readonly sessionStore = inject(SessionStore);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  private readonly query = injectQuery(() => ({
    ...this.favoriteApi.favoritesQuery(this.collection.model(), this.collection.action().id),
    enabled: this.collection.model() !== '',
  }));
  private readonly fieldsKnown = computed(() => Object.keys(this.collection.fields()).length > 0);
  readonly favorites = computed(() => this.labelled(this.query.data() ?? []));

  constructor() {
    this.collection.awaitDefaultSearch();
    effect(() => {
      const state = this.collection.state();
      const favorites = this.query.isError() ? [] : this.query.data();
      if (!favorites || !this.collection.searchReady() || !this.fieldsKnown() || state.defaultFavoriteHandled()) {
        return;
      }
      state.defaultFavoriteHandled.set(true);
      const searchArch = this.collection.searchArch();
      if (state.facets(searchArch).length > 0) {
        return;
      }
      const labelled = this.labelled(favorites);
      const preferred = labelled.find((favorite) => favorite.isDefault && !favorite.shared);
      const chosen = preferred ?? labelled.find((favorite) => favorite.isDefault);
      if (chosen) {
        state.applyFavorite(chosen);
      } else {
        state.applySearchDefaults(this.collection.actionContext(), searchArch);
      }
    });
  }

  async save(choice: FavoriteChoice): Promise<void> {
    const user = this.sessionStore.user();
    if (!user) {
      return;
    }
    const state = this.collection.state();
    const saved = await this.errorReporter.attempt(async () => {
      await this.favoriteApi.save({
        ...choice,
        model: this.collection.model(),
        actionId: this.collection.action().id,
        domain: state.searchDomain(this.collection.searchArch()),
        groupBy: state.groupBy()?.groupBy ?? null,
        userId: user.id,
      });
      await this.refresh();
    });
    if (saved) {
      this.toastStore.show('success', this.transloco.translate('search.favoriteSaved'));
    }
  }

  async remove(id: number): Promise<void> {
    await this.errorReporter.attempt(async () => {
      await this.favoriteApi.remove(id);
      const state = this.collection.state();
      if (state.favorite()?.id === id) {
        state.favorite.set(null);
      }
      await this.refresh();
    });
  }

  private labelled(favorites: readonly Favorite[]): Favorite[] {
    const fields = this.collection.fields();
    return favorites.map((favorite) =>
      favorite.groupBy
        ? {
            ...favorite,
            groupBy: {
              ...favorite.groupBy,
              label: fields[favorite.groupBy.groupBy]?.string ?? favorite.groupBy.groupBy,
            },
          }
        : favorite,
    );
  }

  private refresh(): Promise<void> {
    return this.queryClient.invalidateQueries({
      queryKey: FavoriteApi.queryKey(this.collection.model(), this.collection.action().id),
    });
  }
}
