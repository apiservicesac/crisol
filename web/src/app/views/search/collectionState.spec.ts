import { CollectionState } from './collectionState';
import { ActionContext } from '../../core/actions/actionContext';
import type { Favorite } from '../../core/api/types/favorite';
import type { SearchArch } from './searchArch';

describe('collection state favorites', () => {
  const arch: SearchArch = {
    fields: [],
    filterGroups: [[{ name: 'companies', label: 'Companies', domain: [['is_company', '=', true]] }]],
    groupBys: [],
    panelSections: [],
  };
  const favorite: Favorite = {
    id: 7,
    name: 'Peruvian companies',
    domain: [['country_id.code', '=', 'PE']],
    groupBy: { groupBy: 'city', label: 'City' },
    isDefault: true,
    shared: false,
  };

  it('replaces the search with the favorite and keeps its grouping', () => {
    const state = new CollectionState();
    state.addFieldSearch({ fieldName: 'name', label: 'Name', text: 'acme' });
    state.applyFavorite(favorite);
    expect(state.fieldSearches()).toEqual([]);
    expect(state.groupBy()).toEqual({ groupBy: 'city', label: 'City' });
    expect(state.facets(arch).map((facet) => facet.key)).toEqual(['favorite:', 'groupBy:']);
  });

  it('adds the favorite domain to the search and saves only the facets', () => {
    const state = new CollectionState();
    state.applyFavorite(favorite);
    state.toggleFilter('companies');
    expect(state.searchDomain(arch)).toEqual([
      ['country_id.code', '=', 'PE'],
      ['is_company', '=', true],
    ]);
    expect(state.domain(arch, [['active', '=', true]])).toEqual([
      ['active', '=', true],
      ['country_id.code', '=', 'PE'],
      ['is_company', '=', true],
    ]);
    state.removeFacet('favorite:', arch);
    expect(state.favorite()).toBeNull();
  });
});

describe('collection state search defaults', () => {
  it("turns on the filters named by the action's search_default_ context", () => {
    const arch: SearchArch = {
      fields: [],
      filterGroups: [
        [
          { name: 'app', label: 'Apps', domain: [['application', '=', true]] },
          { name: 'extra', label: 'Extra', domain: [['application', '=', false]] },
        ],
      ],
      groupBys: [{ name: 'category', groupBy: 'category_id', label: 'Category' }],
      panelSections: [],
    };
    const state = new CollectionState();
    state.applySearchDefaults(
      new ActionContext({ search_default_app: 1, search_default_extra: 0, search_default_category: 1, module: 'x' }),
      arch,
    );
    expect(state.activeFilters()).toEqual(['app']);
    expect(state.groupBy()?.groupBy).toBe('category_id');
  });

  it('adds the values picked in the search panel to the domain', () => {
    const arch: SearchArch = { fields: [], filterGroups: [], groupBys: [], panelSections: [] };
    const state = new CollectionState();
    state.selectPanelValue('category_id', 4);
    expect(state.domain(arch, [])).toEqual([['category_id', '=', 4]]);
    state.selectPanelValue('category_id', null);
    expect(state.domain(arch, [])).toEqual([]);
  });
});
