import { signal } from '@angular/core';
import type { Domain } from '../../core/api/types/domain';
import { domainAnd, domainOr } from '../../core/arch/domainAlgebra';
import type { Favorite } from '../../core/api/types/favorite';
import type { GroupBySpec } from '../../core/api/types/groupBySpec';
import type { SearchArch } from './searchArch';
import type { FieldSearch, SearchFacet } from './searchFacet';

/** How an action shows its records: from a list or a kanban arch. */
export type CollectionViewType = 'list' | 'kanban';

export function isCollectionViewType(mode: string): mode is CollectionViewType {
  return mode === 'list' || mode === 'kanban';
}

/**
 * What the user did on one action: view type, search facets, grouping, order, page and the ids last shown
 * (the form pager walks them). It outlives the screen so going back from a record restores it.
 */
export class CollectionState {
  static readonly pageSize = 80;
  /** Lists count their records up to this many, then show `10000+` (Odoo's `count_limit`). */
  static readonly countLimit = 10000;
  static readonly searchDefaultPrefix = 'search_default_';

  /** null until the user switches views: the action's first view mode applies. */
  readonly viewType = signal<CollectionViewType | null>(null);

  /** The view type shown for an action: the one chosen, else the action's first. */
  activeViewType(viewModes: readonly string[]): CollectionViewType {
    const available = viewModes.filter(isCollectionViewType);
    const chosen = this.viewType();
    return chosen && available.includes(chosen) ? chosen : (available[0] ?? 'list');
  }
  readonly fieldSearches = signal<FieldSearch[]>([]);
  readonly activeFilters = signal<string[]>([]);
  readonly groupBy = signal<GroupBySpec | null>(null);
  /** The favorite applied, whose domain joins the search. */
  readonly favorite = signal<Favorite | null>(null);
  /** Whether the action's default favorite was applied (or the user searched first). */
  readonly defaultFavoriteHandled = signal(false);
  readonly order = signal('');
  /** The value picked in each section of the search panel, by field; a section without one shows all. */
  readonly panelValues = signal<Readonly<Record<string, number | string>>>({});
  readonly offset = signal(0);
  readonly shownOptionalColumns = signal<string[]>([]);
  readonly recordIds = signal<number[]>([]);

  addFieldSearch(search: FieldSearch): void {
    this.fieldSearches.update((searches) => [...searches, search]);
    this.offset.set(0);
  }

  toggleFilter(filterName: string): void {
    this.activeFilters.update((names) =>
      names.includes(filterName) ? names.filter((name) => name !== filterName) : [...names, filterName],
    );
    this.offset.set(0);
  }

  /** Picks a value of a search panel section, or none (All). */
  selectPanelValue(fieldName: string, value: number | string | null): void {
    this.panelValues.update((values) => {
      const others = Object.entries(values).filter(([name]) => name !== fieldName);
      return Object.fromEntries(value === null ? others : [...others, [fieldName, value]]);
    });
    this.offset.set(0);
  }

  toggleGroupBy(spec: GroupBySpec): void {
    this.groupBy.update((current) => (current?.groupBy === spec.groupBy ? null : spec));
    this.offset.set(0);
  }

  /** Replaces the search with a favorite: its domain and grouping. */
  applyFavorite(favorite: Favorite): void {
    this.fieldSearches.set([]);
    this.activeFilters.set([]);
    this.favorite.set(favorite);
    this.groupBy.set(favorite.groupBy);
    this.defaultFavoriteHandled.set(true);
    this.offset.set(0);
  }

  /**
   * The filters (and the grouping) an action turns on by its context, Odoo's `search_default_<filter name>`, when it
   * opens without a default favorite.
   */
  applySearchDefaults(context: Record<string, unknown>, arch: SearchArch): void {
    const wanted = Object.entries(context)
      .filter(([key, value]) => key.startsWith(CollectionState.searchDefaultPrefix) && Boolean(value))
      .map(([key]) => key.slice(CollectionState.searchDefaultPrefix.length));
    const filters = arch.filterGroups.flat().filter((filter) => wanted.includes(filter.name));
    this.activeFilters.set(filters.map((filter) => filter.name));
    const grouping = arch.groupBys.find((spec) => spec.name !== undefined && wanted.includes(spec.name));
    if (grouping) {
      this.groupBy.set(grouping);
    }
  }

  removeFacet(key: string, arch: SearchArch): void {
    const [kind, value] = key.split(':', 2);
    if (kind === 'field') {
      this.fieldSearches.update((searches) => searches.filter((search) => search.fieldName !== value));
    } else if (kind === 'filters') {
      const groupIndex = Number(value);
      const groupNames = new Set(arch.filterGroups[groupIndex]?.map((filter) => filter.name));
      this.activeFilters.update((names) => names.filter((name) => !groupNames.has(name)));
    } else if (kind === 'groupBy') {
      this.groupBy.set(null);
    } else if (kind === 'favorite') {
      this.favorite.set(null);
    }
    this.offset.set(0);
  }

  clearSearch(): void {
    this.favorite.set(null);
    this.fieldSearches.set([]);
    this.activeFilters.set([]);
    this.groupBy.set(null);
    this.offset.set(0);
  }

  removeLastFacet(arch: SearchArch): void {
    const last = this.facets(arch).at(-1);
    if (last) {
      this.removeFacet(last.key, arch);
    }
  }

  facets(arch: SearchArch): SearchFacet[] {
    const facets: SearchFacet[] = [];
    const favorite = this.favorite();
    if (favorite) {
      facets.push({ key: 'favorite:', icon: 'star', label: null, values: [favorite.name] });
    }
    for (const [fieldName, searches] of this.searchesByField()) {
      facets.push({
        key: `field:${fieldName}`,
        icon: null,
        label: searches[0]?.label ?? fieldName,
        values: searches.map((search) => search.text),
      });
    }
    arch.filterGroups.forEach((group, groupIndex) => {
      const active = group.filter((filter) => this.activeFilters().includes(filter.name));
      if (active.length > 0) {
        facets.push({
          key: `filters:${groupIndex}`,
          icon: 'filter',
          label: null,
          values: active.map((filter) => filter.label),
        });
      }
    });
    const groupBy = this.groupBy();
    if (groupBy) {
      facets.push({ key: 'groupBy:', icon: 'groupBy', label: null, values: [groupBy.label] });
    }
    return facets;
  }

  /**
   * Action domain AND the favorite AND each field facet (its values OR-ed) AND each filter group (its filters
   * OR-ed) AND the values picked in the search panel.
   */
  domain(arch: SearchArch, actionDomain: Domain): Domain {
    return domainAnd([actionDomain, this.searchDomain(arch), this.panelDomain()]);
  }

  /** The values picked in the search panel. */
  panelDomain(): Domain {
    return domainAnd(Object.entries(this.panelValues()).map(([fieldName, value]): Domain => [[fieldName, '=', value]]));
  }

  /** The domain of the facets alone, which a favorite saves. */
  searchDomain(arch: SearchArch): Domain {
    const fieldDomains = [...this.searchesByField()].map(([fieldName, searches]) =>
      domainOr(searches.map((search): Domain => [[fieldName, 'ilike', search.text]])),
    );
    const filterDomains = arch.filterGroups
      .map((group) => group.filter((filter) => this.activeFilters().includes(filter.name)))
      .filter((active) => active.length > 0)
      .map((active) => domainOr(active.map((filter) => filter.domain)));
    return domainAnd([this.favorite()?.domain ?? [], ...fieldDomains, ...filterDomains]);
  }

  private searchesByField(): Map<string, FieldSearch[]> {
    const grouped = new Map<string, FieldSearch[]>();
    for (const search of this.fieldSearches()) {
      grouped.set(search.fieldName, [...(grouped.get(search.fieldName) ?? []), search]);
    }
    return grouped;
  }
}
