import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import { IconButton } from '../../design/iconButton/iconButton';
import { Input } from '../../design/input/input';
import { Combobox } from '../../design/combobox/combobox';
import type { ComboboxOption } from '../../design/combobox/comboboxItems';
import type { CollectionState } from './collectionState';
import type { Favorite } from '../../core/api/types/favorite';
import type { FavoriteChoice } from '../../core/api/types/favoriteChoice';
import type { SearchArch } from './searchArch';

/**
 * Filters, Group by and Favorites (saved searches, `ir.filters`) in three columns centred under the search pill; a
 * chosen entry is in the accent with a tick at its left.
 */
@Component({
  selector: 'crisol-search-menu',
  imports: [Button, Checkbox, Icon, IconButton, Input, Combobox, TranslocoPipe],
  templateUrl: './searchMenu.html',
  host: {
    class:
      'absolute top-full left-1/2 z-30 mt-1 grid max-w-[calc(100vw-32px)] -translate-x-1/2 animate-pop-in ' +
      'overflow-hidden rounded-xl border border-line bg-surface text-base shadow-overlay',
    '[class]': "favoritesShown() ? 'w-172.5 md:grid-cols-3' : 'w-115 md:grid-cols-2'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchMenu {
  readonly state = input.required<CollectionState>();
  readonly arch = input.required<SearchArch>();
  readonly groupableFields = input.required<ComboboxOption[]>();
  readonly favorites = input.required<Favorite[]>();
  readonly favoritesShown = input(true);
  readonly favoriteSaved = output<FavoriteChoice>();
  readonly favoriteRemoved = output<number>();

  protected readonly saving = signal(false);
  protected readonly favoriteName = signal('');
  protected readonly favoriteDefault = signal(false);
  protected readonly favoriteShared = signal(false);

  protected readonly customGroupValue = computed(() => {
    const groupBy = this.state().groupBy()?.groupBy ?? '';
    return this.arch().groupBys.some((spec) => spec.groupBy === groupBy) ? '' : groupBy;
  });

  protected readonly customGroupLabel = computed(
    () => this.groupableFields().find((option) => option.key === this.customGroupValue())?.label ?? '',
  );

  protected isFilterActive(filterName: string): boolean {
    return this.state().activeFilters().includes(filterName);
  }

  protected isFavoriteActive(id: number): boolean {
    return this.state().favorite()?.id === id;
  }

  protected inputText(event: Event): string {
    return event.target instanceof HTMLInputElement ? event.target.value : '';
  }

  protected save(event: Event): void {
    event.preventDefault();
    const name = this.favoriteName().trim();
    if (name === '') {
      return;
    }
    this.favoriteSaved.emit({ name, isDefault: this.favoriteDefault(), shared: this.favoriteShared() });
    this.saving.set(false);
    this.favoriteName.set('');
    this.favoriteDefault.set(false);
    this.favoriteShared.set(false);
  }

  protected isGroupActive(groupBy: string): boolean {
    return this.state().groupBy()?.groupBy === groupBy;
  }

  protected chooseCustomGroup(fieldName: string): void {
    const option = this.groupableFields().find((candidate) => candidate.key === fieldName);
    if (option) {
      this.state().toggleGroupBy({ groupBy: option.key, label: option.label });
    } else {
      this.state().groupBy.set(null);
    }
  }

  protected readonly tickClasses =
    'absolute top-1/2 left-5 h-1.5 w-2.5 -translate-y-[70%] -rotate-45 border-b-[1.6px] border-l-[1.6px] border-accent';

  protected itemClasses(active: boolean): string {
    return (
      'relative flex min-h-8 w-full items-center py-1.25 pr-3 pl-10 text-left transition-colors duration-100 ' +
      'hover:bg-hover ' +
      (active ? 'text-accent' : 'text-ink')
    );
  }
}
