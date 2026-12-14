import { Router } from '@angular/router';
import { Viewport } from '../../core/layout/viewport';
import { AddonComponent } from '../../core/registry/addonComponent';
import { InstalledAddons } from '../../core/registry/installedAddons';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import { ListSelection } from '../list/listSelection';
import type { RecordOpening } from '../list/listView';
import { Injectable, computed, effect, inject, signal, untracked, type Signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ActionContext } from '../../core/actions/actionContext';
import { ModelApi } from '../../core/api/modelApi';
import { RecordApi } from '../../core/api/recordApi';
import type { Domain } from '../../core/api/types/domain';
import type { ArchElement } from '../../core/api/types/archElement';
import type { ViewType } from '../../core/api/types/viewType';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { DomainAlgebra } from '../../core/arch/domainAlgebra';
import { ToastStore } from '../../core/feedback/toastStore';
import { ActionHelpParser } from '../../core/format/actionHelpParser';
import { FieldTypes } from '../../core/format/fieldTypes';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { CardFields } from '../kanban/cardFields';
import { KanbanProgress } from '../kanban/kanbanProgress';
import type { CardField } from '../kanban/kanbanCard';
import { ListEditing } from '../list/editing/listEditing';
import { OptionalColumnChoice } from '../list/optionalColumnChoice';
import { ActionSearchContext } from '../search/actionSearchContext';
import { CollectionState } from '../search/collectionState';
import type { DrillDown } from '../search/collectionState';
import { CollectionStateStore } from '../search/collectionStateStore';
import { SearchArchParser } from '../search/searchArchParser';
import { CollectionPager } from './collectionPager';
import { CollectionQueries } from './collectionQueries';

@Injectable()
export class CollectionController {
  static readonly aggregatedViewTypes: readonly string[] = ['pivot', 'graph', 'calendar'];
  private readonly stateStore = inject(CollectionStateStore);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly searchContext = inject(ActionSearchContext);
  private readonly router = inject(Router);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly viewport = inject(Viewport);
  private readonly queryClient = inject(QueryClient);
  private readonly trailSource = signal<Signal<readonly ResolvedStackEntry[]>>(signal([]));
  private readonly trail = computed(() => this.trailSource()());

  readonly pageSize = CollectionState.pageSize;
  readonly action = computed(() => {
    const top = this.trail().at(-1);
    if (!top) {
      throw new Error('A collection needs an action');
    }
    return top.action;
  });
  readonly model = computed(() => this.action().model);
  readonly actionContext = computed(() => new ActionContext(this.action().context));
  private readonly addons = inject(InstalledAddons);
  private readonly registeredViewTypes = (inject(RegistryTokens.viewTypes, { optional: true }) ?? []).flat();
  readonly viewDefinitions = computed(() => {
    const available = this.addons.filter(this.registeredViewTypes);
    const definitions = this.action().view_modes.flatMap((mode) =>
      available.filter((definition) => definition.viewType === mode).slice(-1),
    );
    const list = available.filter((definition) => definition.viewType === 'list').slice(-1);
    return definitions.length > 0 ? definitions : list;
  });
  readonly viewTypes = computed(() => this.viewDefinitions().map((definition) => definition.viewType));
  readonly state = computed(() => this.stateStore.for(this.action().id));
  readonly viewType = computed(() => {
    const chosen = this.state().viewType();
    return chosen && this.viewTypes().includes(chosen) ? chosen : (this.viewTypes()[0] ?? 'list');
  });
  readonly viewDefinition = computed(
    () => this.viewDefinitions().find((definition) => definition.viewType === this.viewType()) ?? null,
  );
  readonly aggregatedView = computed(() => CollectionController.aggregatedViewTypes.includes(this.viewType()));
  readonly nextViewDefinition = computed(() => {
    const definitions = this.viewDefinitions();
    const index = definitions.findIndex((definition) => definition.viewType === this.viewType());
    return definitions[(index + 1) % definitions.length] ?? null;
  });
  readonly selection = new ListSelection();
  private readonly columnChoice = new OptionalColumnChoice(computed(() => this.state().shownOptionalColumns));
  private readonly queries = new CollectionQueries(this.recordApi, this.searchContext, {
    model: this.model,
    fields: computed(() => this.fields()),
    domain: computed(() => this.domain()),
    state: this.state,
    columnChoice: this.columnChoice,
  });

  private readonly fieldsQuery = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.model()),
    meta: { errorDisplay: 'inline' },
    enabled: this.model() !== '',
  }));
  private readonly viewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.model(), this.viewType()),
    meta: { errorDisplay: 'inline' },
    enabled: this.model() !== '',
  }));
  private readonly searchViewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.model(), 'search'),
    enabled: this.model() !== '',
  }));

  readonly fields = computed(() => this.fieldsQuery.data() ?? {});
  readonly searchArch = computed(() =>
    SearchArchParser.parseSearchArch(this.searchViewQuery.data()?.arch, this.fields()),
  );
  readonly searchReady = computed(() => !this.searchViewQuery.isPending());
  readonly groupableFields = computed(() =>
    Object.entries(this.fields())
      .flatMap(([name, field]) =>
        field && FieldTypes.isGroupableFieldType(field.type) ? [{ key: name, label: field.string }] : [],
      )
      .sort((left, right) => left.label.localeCompare(right.label)),
  );

  private readonly allColumns = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'list' && this.fieldsQuery.data() ? this.queries.allColumns(arch) : [];
  });
  readonly optionalColumns = computed(() => this.allColumns().filter((column) => column.optional !== null));
  readonly shownOptional = computed(() =>
    this.optionalColumns()
      .filter((column) => this.columnChoice.isShown(column))
      .map((column) => column.name),
  );
  readonly columns = computed(() => this.columnChoice.shownOf(this.allColumns()));
  readonly skeletonColumnCount = computed(() => Math.max(this.columns().length, 3));
  readonly cardFields = computed<CardField[]>(() => {
    const arch = this.viewQuery.data()?.arch;
    if (!arch || this.viewType() !== 'kanban') {
      return [];
    }
    return CardFields.buildCardFields(arch, this.fields());
  });
  readonly kanbanProgress = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'kanban' ? KanbanProgress.of(arch, this.fields()) : null;
  });
  readonly viewArch = computed(() => this.viewQuery.data()?.arch ?? null);
  readonly capabilities = computed(() => ArchCapabilities.of(this.viewQuery.data()?.arch));
  readonly canCreate = computed(() => this.capabilities().create);
  readonly listArch = computed(() => (this.viewType() === 'list' ? (this.viewQuery.data()?.arch ?? null) : null));
  readonly editing = computed(() => {
    const position = this.capabilities().editable;
    return position && this.viewType() === 'list' && this.capabilities().edit
      ? new ListEditing(position, () => this.actionContext().defaults())
      : null;
  });
  readonly cardButtons = computed<ArchElement[]>(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'kanban' ? CardFields.buildCardButtons(arch) : [];
  });
  readonly cardsOpen = computed(() => this.capabilities().open);
  readonly appCards = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return (
      this.viewType() === 'kanban' && arch !== undefined && new ArchElementReader(arch).hasClass('o_modules_kanban')
    );
  });
  private readonly fieldNames = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch ? this.queries.fieldNames(this.viewType(), arch) : [];
  });
  private readonly defaultSearchAwaited = signal(false);
  private readonly ready = computed(
    () =>
      this.fieldNames().length > 0 &&
      !this.searchViewQuery.isPending() &&
      (!this.defaultSearchAwaited() || this.state().defaultFavoriteHandled()),
  );

  readonly activeRecord = computed(() => {
    const trail = this.trail();
    const top = trail.at(-1);
    const previous = trail.at(-2);
    const activeId = top?.activeId ?? null;
    return activeId !== null && previous ? { model: previous.action.model, id: activeId } : null;
  });
  private readonly activeDomain = computed<Domain>(() => this.actionContext().activeDomain(this.activeRecord()));
  readonly domain = computed(() =>
    this.state().domain(this.searchArch(), DomainAlgebra.domainAnd([this.action().domain, this.activeDomain()])),
  );
  readonly panelBaseDomain = computed(() =>
    DomainAlgebra.domainAnd([this.action().domain, this.activeDomain(), this.state().searchDomain(this.searchArch())]),
  );
  private readonly groupsQuery = injectQuery(() => ({
    ...this.queries.groups(this.columns()),
    enabled: this.state().groupBy() !== null && this.ready() && !this.aggregatedView(),
    meta: { errorDisplay: 'inline' },
  }));
  readonly grouping = computed(() =>
    this.state().groupBy() && !this.groupsQuery.isError() ? (this.groupsQuery.data() ?? null) : null,
  );
  private readonly ungrouped = computed(() => this.state().groupBy() === null || this.groupsQuery.isError());

  readonly recordsQuery = injectQuery(() => ({
    ...this.queries.records(this.fieldNames()),
    enabled: this.ready() && this.ungrouped() && !this.aggregatedView(),
    meta: { errorDisplay: 'inline' },
  }));

  readonly records = computed(() => (this.ungrouped() ? (this.recordsQuery.data()?.records ?? []) : []));
  readonly recordIds = computed(() => this.records().map((record) => record.id));
  readonly total = computed(() => this.recordsQuery.data()?.total ?? 0);
  readonly totalLimited = computed(() => this.recordsQuery.data()?.total_limited ?? false);
  readonly setupError = computed(() => this.fieldsQuery.error() ?? this.viewQuery.error());
  private readonly viewComponentLoad = new AddonComponent(this.viewDefinition);
  readonly viewComponent = this.viewComponentLoad.component;
  readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      this.viewQuery.isPending() ||
      (!this.aggregatedView() && (this.ungrouped() ? this.recordsQuery.isPending() : this.groupsQuery.isPending())),
  );
  readonly settled = computed(
    () => this.setupError() !== null || (!this.loading() && !this.viewComponentLoad.loading()),
  );
  readonly help = computed(() => ActionHelpParser.parseActionHelp(this.action().help));
  readonly hasFacets = computed(() => this.state().facets(this.searchArch()).length > 0);
  readonly isEmpty = computed(() => {
    if (this.aggregatedView() || this.editing()?.row() === ListEditing.newRow) {
      return false;
    }
    const grouping = this.grouping();
    return grouping ? grouping.groups.length === 0 : this.records().length === 0;
  });

  readonly pagerLabel = computed(() =>
    CollectionPager.label(this.grouping(), this.total(), this.state().offset(), this.totalLimited()),
  );

  constructor() {
    this.searchContext.follow(computed(() => this.action().context));
    effect(() => {
      if (this.groupsQuery.isError()) {
        untracked(() => {
          this.toastStore.show('danger', this.transloco.translate('search.groupingFailed'));
        });
      }
    });
  }

  follow(trail: Signal<readonly ResolvedStackEntry[]>): void {
    this.trailSource.set(trail);
  }

  awaitDefaultSearch(): void {
    this.defaultSearchAwaited.set(true);
  }

  async switchView(viewType: ViewType): Promise<void> {
    const definition = this.viewDefinitions().find((candidate) => candidate.viewType === viewType);
    try {
      if (definition) {
        await this.addons.load(definition);
      }
      const view = await this.queryClient.query({
        ...this.modelApi.viewQuery(this.model(), viewType),
        staleTime: 'static',
      });
      if (this.ready() && !CollectionController.aggregatedViewTypes.includes(viewType)) {
        await (this.state().groupBy() === null
          ? this.queryClient.query({
              ...this.queries.records(this.queries.fieldNames(viewType, view.arch)),
              staleTime: 'static',
            })
          : this.queryClient.query({
              ...this.queries.groups(viewType === 'list' ? this.queries.shownColumns(view.arch) : []),
              staleTime: 'static',
            }));
      }
    } catch {
      // The view shows why it cannot load.
    }
    this.state().viewType.set(viewType);
  }

  retrySetup(): void {
    void this.fieldsQuery.refetch();
    void this.viewQuery.refetch();
  }

  movePage(step: number): void {
    const offset = this.state().offset() + step * CollectionState.pageSize;
    this.state().offset.set(Math.max(0, offset));
  }

  changeOrder(order: string): void {
    this.state().order.set(order);
    this.state().offset.set(0);
  }

  toggleOptionalColumn(columnName: string): void {
    this.columnChoice.toggle(columnName);
  }

  openDrillDown(drillDown: DrillDown): void {
    this.state().drillDown.set(drillDown);
    this.state().offset.set(0);
    const listed = this.viewTypes().find((viewType) => !CollectionController.aggregatedViewTypes.includes(viewType));
    if (listed) {
      void this.switchView(listed);
    }
  }

  openRecord(opening: RecordOpening): void {
    this.state().recordIds.set(opening.recordIds);
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), opening.recordId)),
    );
  }

  createRecord(): void {
    const editing = this.editing();
    if (editing && !this.grouping() && !this.viewport.isPhone()) {
      void editing.edit(ListEditing.newRow);
      return;
    }
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), CrisolUrl.newRecord)),
    );
  }
}
