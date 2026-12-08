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

/** Filters, Group by and Favorites (saved searches, `ir.filters`), opened from the search bar toggle. */
@Component({
  selector: 'crisol-search-menu',
  imports: [Button, Checkbox, Icon, IconButton, Input, Combobox, TranslocoPipe],
  templateUrl: './searchMenu.html',
  host: {
    class:
      'absolute top-full right-0 left-0 z-30 mt-1 grid rounded-xl border border-line bg-surface px-1.5 py-3 ' +
      'shadow-overlay md:right-auto md:w-160 md:grid-cols-3',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchMenu {
  readonly state = input.required<CollectionState>();
  readonly arch = input.required<SearchArch>();
  readonly groupableFields = input.required<ComboboxOption[]>();
  readonly favorites = input.required<Favorite[]>();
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

  protected itemClasses(active: boolean): string {
    return (
      'flex w-full items-center gap-1.5 rounded-sm px-2.5 py-1.75 text-left hover:bg-sunken disabled:cursor-not-allowed ' +
      'disabled:text-subtle disabled:hover:bg-transparent ' +
      (active ? 'font-semibold text-accent' : 'text-ink')
    );
  }
}
