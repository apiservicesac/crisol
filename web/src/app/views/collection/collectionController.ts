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
import type { ArchElement, ViewType } from '../../core/api/types/viewArch';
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
import type { ListColumn } from '../list/listColumn';
import { ListColumnBuilder } from '../list/listColumnBuilder';
import { ActionSearchContext } from '../search/actionSearchContext';
import { CollectionState } from '../search/collectionState';
import { CollectionStateStore } from '../search/collectionStateStore';
import { SearchArchParser } from '../search/searchArchParser';

/**
 * The records a list or kanban action shows: its views (the one chosen, the search view), the search state of the
 * action, the domain with the record it was opened from, the page or the groups read, and what the arch allows.
 * Provided by the action page; the control panel and the body read it.
 */
@Injectable()
export class CollectionController {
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
  /** The view types of the action an installed module draws, in the action's order; the list without any. */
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
  /** The phone's switch button: the next view type of the action. */
  readonly nextViewDefinition = computed(() => {
    const definitions = this.viewDefinitions();
    const index = definitions.findIndex((definition) => definition.viewType === this.viewType());
    return definitions[(index + 1) % definitions.length] ?? null;
  });
  /** The checked records of a list, which the gear and Print menus act on. */
  readonly selection = new ListSelection();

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
  /** The search view is read (or failed, leaving no filters): the search defaults can apply. */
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
    return arch && this.viewType() === 'list' && this.fieldsQuery.data() ? this.allColumnsOf(arch) : [];
  });
  readonly optionalColumns = computed(() => this.allColumns().filter((column) => column.optional !== null));
  readonly shownOptional = computed(() =>
    this.optionalColumns()
      .filter((column) => this.optionalColumnShown(column))
      .map((column) => column.name),
  );
  readonly columns = computed(() =>
    this.allColumns().filter((column) => column.optional === null || this.optionalColumnShown(column)),
  );
  readonly skeletonColumnCount = computed(() => Math.max(this.columns().length, 3));
  readonly cardFields = computed<CardField[]>(() => {
    const arch = this.viewQuery.data()?.arch;
    if (!arch || this.viewType() !== 'kanban') {
      return [];
    }
    return CardFields.buildCardFields(arch, this.fields());
  });
  /** The kanban arch's `<progressbar>`: each column's split and sum. */
  readonly kanbanProgress = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'kanban' ? KanbanProgress.of(arch, this.fields()) : null;
  });
  /** Odoo's `create`, `edit` and `delete` of the list or kanban arch: New, archiving and deleting. */
  readonly capabilities = computed(() => ArchCapabilities.of(this.viewQuery.data()?.arch));
  readonly canCreate = computed(() => this.capabilities().create);
  readonly listArch = computed(() => (this.viewType() === 'list' ? (this.viewQuery.data()?.arch ?? null) : null));
  /** Odoo's `editable="top"` or `"bottom"` on the list arch: rows and new records are edited in place. */
  readonly editing = computed(() => {
    const position = this.capabilities().editable;
    return position && this.viewType() === 'list' && this.capabilities().edit
      ? new ListEditing(position, () => this.actionContext().defaults())
      : null;
  });
  /** The buttons and links of the kanban arch's `<footer>`. */
  readonly cardButtons = computed<ArchElement[]>(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'kanban' ? CardFields.buildCardButtons(arch) : [];
  });
  /** Odoo's `can_open="0"` (the Apps): a card opens its record only through its Module Info link. */
  readonly cardsOpen = computed(() => this.capabilities().open);
  /** An `o_modules_kanban` arch (the Apps): cards of apps, with their icon tile and ⋮ menu. */
  readonly appCards = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return (
      this.viewType() === 'kanban' && arch !== undefined && new ArchElementReader(arch).hasClass('o_modules_kanban')
    );
  });
  private readonly fieldNames = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch ? this.fieldNamesOf(this.viewType(), arch) : [];
  });
  /** Whether the records wait for the default favorite or search defaults (`FavoritesController`) before loading. */
  private readonly defaultSearchAwaited = signal(false);
  private readonly ready = computed(
    () =>
      this.fieldNames().length > 0 &&
      !this.searchViewQuery.isPending() &&
      (!this.defaultSearchAwaited() || this.state().defaultFavoriteHandled()),
  );

  /** The record this action was opened from (`/crisol/contacts/5/attachments`): the model of the breadcrumb before. */
  readonly activeRecord = computed(() => {
    const trail = this.trail();
    const top = trail.at(-1);
    const previous = trail.at(-2);
    const activeId = top?.activeId ?? null;
    return activeId !== null && previous ? { model: previous.action.model, id: activeId } : null;
  });
  /**
   * Opened from a record, an action whose context names `active_model_field` and `active_id_field` shows only the
   * records pointing at it (the attachments of a contact).
   */
  private readonly activeDomain = computed<Domain>(() => this.actionContext().activeDomain(this.activeRecord()));
  readonly domain = computed(() =>
    this.state().domain(this.searchArch(), DomainAlgebra.domainAnd([this.action().domain, this.activeDomain()])),
  );
  /** What the search finds before the search panel, whose counts follow it. */
  readonly panelBaseDomain = computed(() =>
    DomainAlgebra.domainAnd([this.action().domain, this.activeDomain(), this.state().searchDomain(this.searchArch())]),
  );
  private readonly groupsQuery = injectQuery(() => ({
    ...this.groupsQueryOf(this.columns()),
    enabled: this.state().groupBy() !== null && this.ready(),
    meta: { errorDisplay: 'inline' },
  }));
  readonly grouping = computed(() =>
    this.state().groupBy() && !this.groupsQuery.isError() ? (this.groupsQuery.data() ?? null) : null,
  );
  private readonly ungrouped = computed(() => this.state().groupBy() === null || this.groupsQuery.isError());

  readonly recordsQuery = injectQuery(() => ({
    ...this.recordsQueryOf(this.fieldNames()),
    enabled: this.ready() && this.ungrouped(),
    meta: { errorDisplay: 'inline' },
  }));

  readonly records = computed(() => (this.ungrouped() ? (this.recordsQuery.data()?.records ?? []) : []));
  readonly recordIds = computed(() => this.records().map((record) => record.id));
  readonly total = computed(() => this.recordsQuery.data()?.total ?? 0);
  readonly totalLimited = computed(() => this.recordsQuery.data()?.total_limited ?? false);
  readonly setupError = computed(() => this.fieldsQuery.error() ?? this.viewQuery.error());
  private readonly viewComponentLoad = new AddonComponent(this.viewDefinition);
  /** The component that draws the chosen view type, once its chunk has loaded. */
  readonly viewComponent = this.viewComponentLoad.component;
  readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      this.viewQuery.isPending() ||
      (this.ungrouped() ? this.recordsQuery.isPending() : this.groupsQuery.isPending()),
  );
  /** Everything the records' screen shows has loaded, or failed and shows why. */
  readonly settled = computed(
    () => this.setupError() !== null || (!this.loading() && !this.viewComponentLoad.loading()),
  );
  /** The action's help, the empty view's title and text. */
  readonly help = computed(() => ActionHelpParser.parseActionHelp(this.action().help));
  readonly hasFacets = computed(() => this.state().facets(this.searchArch()).length > 0);
  readonly isEmpty = computed(() => {
    const grouping = this.grouping();
    return grouping ? grouping.groups.length === 0 : this.records().length === 0;
  });

  readonly pagerLabel = computed(() => {
    const grouping = this.grouping();
    if (grouping) {
      return `1-${grouping.groups.length} / ${grouping.groups.length}`;
    }
    const total = this.total();
    const first = total === 0 ? 0 : this.state().offset() + 1;
    const last = this.state().offset() + CollectionState.pageSize;
    return this.totalLimited() ? `${first}-${last} / ${total}+` : `${first}-${Math.min(last, total)} / ${total}`;
  });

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

  /** Called once by the action page, from its constructor, with its breadcrumb stack. */
  follow(trail: Signal<readonly ResolvedStackEntry[]>): void {
    this.trailSource.set(trail);
  }

  /** The records wait until the default search of the action is applied (`state().defaultFavoriteHandled`). */
  awaitDefaultSearch(): void {
    this.defaultSearchAwaited.set(true);
  }

  /**
   * Shows the records in another view type once its arch and records have loaded, so the current view stays until
   * the next one can show at once.
   */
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
      if (this.ready()) {
        await (this.state().groupBy() === null
          ? this.queryClient.query({
              ...this.recordsQueryOf(this.fieldNamesOf(viewType, view.arch)),
              staleTime: 'static',
            })
          : this.queryClient.query({
              ...this.groupsQueryOf(viewType === 'list' ? this.shownColumnsOf(view.arch) : []),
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

  private allColumnsOf(arch: ArchElement): ListColumn[] {
    return ListColumnBuilder.buildListColumns(arch, this.fields(), this.model());
  }

  private shownColumnsOf(arch: ArchElement): ListColumn[] {
    return this.allColumnsOf(arch).filter((column) => column.optional === null || this.optionalColumnShown(column));
  }

  private optionalColumnShown(column: ListColumn): boolean {
    return (column.optional === 'show') !== this.state().shownOptionalColumns().includes(column.name);
  }

  /** The columns (with their image and what computed columns depend on, for in-place edits), or the card fields. */
  private fieldNamesOf(viewType: string, arch: ArchElement): string[] {
    if (viewType !== 'list') {
      return CardFields.buildCardFields(arch, this.fields()).map((entry) => entry.name);
    }
    const names = new Set<string>();
    for (const column of this.shownColumnsOf(arch)) {
      names.add(column.name);
      if (column.imageField) {
        names.add(column.imageField);
      }
      if (column.presentation.currencyField) {
        names.add(column.presentation.currencyField);
      }
      for (const dependency of column.field.depends ?? []) {
        names.add(dependency.split('.')[0] ?? dependency);
      }
    }
    return [...names].filter((name) => this.fields()[name] !== undefined);
  }

  private recordsQueryOf(fieldNames: string[]) {
    const order = this.state().order();
    return this.recordApi.searchReadQuery(this.model(), {
      domain: this.domain(),
      fields: fieldNames,
      ...(order ? { order } : {}),
      limit: CollectionState.pageSize,
      offset: this.state().offset(),
      count_limit: CollectionState.countLimit,
      context: this.searchContext.context(),
    });
  }

  private groupsQueryOf(columns: readonly ListColumn[]) {
    return this.recordApi.readGroupQuery(this.model(), {
      domain: this.domain(),
      groupby: this.state().groupBy()?.groupBy ?? '',
      aggregates: columns.filter((column) => column.aggregate !== null).map((column) => column.name),
      context: this.searchContext.context(),
    });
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
    this.state().shownOptionalColumns.update((names) =>
      names.includes(columnName) ? names.filter((name) => name !== columnName) : [...names, columnName],
    );
  }

  /** Opens a record of the collection above it in the breadcrumbs; the form's pager walks `recordIds`. */
  openRecord(opening: RecordOpening): void {
    this.state().recordIds.set(opening.recordIds);
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), opening.recordId)),
    );
  }

  /** New: a line edited in place in an editable list, else the form of a new record. */
  createRecord(): void {
    const editing = this.editing();
    if (editing && !this.grouping() && !this.viewport.isPhone()) {
      void editing.edit('new');
      return;
    }
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), CrisolUrl.newRecord)),
    );
  }
}
