import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal } from '@angular/core';
import { ScreenTrail } from '../../core/router/screenTrail';
import { RecordMutations } from '../../core/data/recordMutations';
import { ActionContext } from '../../core/actions/actionContext';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ContentApi } from '../../core/api/contentApi';
import { FavoriteApi } from '../../core/api/favoriteApi';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import type { ArchElement } from '../../core/api/types/viewArch';
import type { Domain } from '../../core/api/types/domain';
import { pluralKey } from '../../core/i18n/pluralKey';
import { ModelApi } from '../../core/api/modelApi';
import { RecordApi } from '../../core/api/recordApi';
import { isGroupableFieldType } from '../../core/format/fieldTypes';
import { parseActionHelp } from '../../core/format/actionHelp';
import { Viewport } from '../../core/layout/viewport';
import { SessionStore } from '../../core/session/sessionStore';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { IconButton } from '../../design/iconButton/iconButton';
import { ToastStore } from '../../core/feedback/toastStore';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { Breadcrumbs } from '../../views/controlPanel/breadcrumbs';
import { injectTrailBreadcrumbs } from '../../views/controlPanel/trailBreadcrumbs';
import { CollectionState, isCollectionViewType, type CollectionViewType } from '../../views/search/collectionState';
import { CollectionStateStore } from '../../views/search/collectionStateStore';
import type { FavoriteChoice } from '../../core/api/types/favoriteChoice';
import { ControlPanel } from '../../views/controlPanel/controlPanel';
import { GearMenu } from '../../views/controlPanel/gearMenu';
import { PrintMenu } from '../../views/controlPanel/printMenu';
import { Pager } from '../../views/controlPanel/pager';
import { SearchBar } from '../../views/search/searchBar';
import { SearchPanel } from '../../views/search/searchPanel';
import { parseSearchArch } from '../../views/search/searchArch';
import { ViewSwitcher } from '../../views/controlPanel/viewSwitcher';
import { AttachmentsButton } from '../../views/chatter/attachmentsButton';
import type { CardField } from '../../views/kanban/kanbanCard';
import { KanbanSkeleton } from '../../views/kanban/kanbanSkeleton';
import { KanbanView } from '../../views/kanban/kanbanView';
import { injectBulkActions } from '../../views/list/bulkActions';
import { buildListColumns } from '../../views/list/listColumn';
import { ListEditing } from '../../views/list/editing/listEditing';
import { ListSelection } from '../../views/list/listSelection';
import { ListSkeleton } from '../../views/list/listSkeleton';
import { ListView, type RecordOpening } from '../../views/list/listView';
import { MobileListGroup } from '../../views/list/mobile/mobileListGroup';
import { MobileRecordRow } from '../../views/list/mobile/mobileRecordRow';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { buildCardButtons, buildCardFields } from '../../views/kanban/cardFields';
import { ActionSearchContext } from '../../views/search/actionSearchContext';
import { domainAnd } from '../../core/arch/domainAlgebra';

/** The window action on top of the stack shown as a list or kanban, with its control panel. */
@Component({
  selector: 'crisol-action-page',
  imports: [
    Breadcrumbs,
    Button,
    ControlPanel,
    EmptyState,
    GearMenu,
    IconButton,
    PrintMenu,
    KanbanSkeleton,
    KanbanView,
    ListSkeleton,
    ListView,
    MobileListGroup,
    MobileRecordRow,
    Pager,
    SearchBar,
    SearchPanel,
    TranslocoPipe,
    ViewSwitcher,
  ],
  templateUrl: './actionPage.html',
  providers: [ActionSearchContext, ScreenTrail],
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActionPage {
  protected readonly viewport = inject(Viewport);
  private readonly stateStore = inject(CollectionStateStore);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly contentApi = inject(ContentApi);
  private readonly queryClient = inject(QueryClient);
  private readonly mutations = inject(RecordMutations);
  private readonly favoriteApi = inject(FavoriteApi);
  private readonly sessionStore = inject(SessionStore);

  /** The resolved breadcrumb stack; its last entry is this action without a record. */
  readonly trail = input.required<ResolvedStackEntry[]>();

  protected readonly pageSize = CollectionState.pageSize;
  protected readonly selection = new ListSelection();
  /** The selected records, which the Print menu prints. */
  protected readonly selectedIds = computed(() => [...this.selection.ids()]);
  protected readonly phoneSearchOpen = signal(false);

  protected readonly action = computed(() => {
    const top = this.trail().at(-1);
    if (!top) {
      throw new Error('An action page needs a stack');
    }
    return top.action;
  });
  protected readonly breadcrumbs = injectTrailBreadcrumbs(
    this.trail,
    computed(() => this.action().name),
  );
  private readonly model = computed(() => this.action().model);
  private readonly actionContext = computed(() => new ActionContext(this.action().context));
  private readonly searchContext = inject(ActionSearchContext);
  protected readonly viewTypes = computed<CollectionViewType[]>(() => {
    const modes = this.action().view_modes;
    const collectionModes = modes.filter(isCollectionViewType);
    return collectionModes.length > 0 ? collectionModes : ['list'];
  });
  protected readonly state = computed(() => this.stateStore.for(this.action().id));
  protected readonly viewType = computed(() => {
    const chosen = this.state().viewType();
    return chosen && this.viewTypes().includes(chosen) ? chosen : (this.viewTypes()[0] ?? 'list');
  });
  protected readonly otherViewType = computed<CollectionViewType>(() =>
    this.viewType() === 'list' ? 'kanban' : 'list',
  );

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

  protected readonly fields = computed(() => this.fieldsQuery.data() ?? {});
  protected readonly searchArch = computed(() => parseSearchArch(this.searchViewQuery.data()?.arch, this.fields()));
  private readonly favoritesQuery = injectQuery(() => ({
    ...this.favoriteApi.favoritesQuery(
      this.model(),
      this.action().id,
      (fieldName) => this.fields()[fieldName]?.string ?? fieldName,
    ),
    enabled: this.model() !== '' && this.fieldsQuery.isSuccess(),
  }));
  protected readonly favorites = computed(() => this.favoritesQuery.data() ?? []);
  protected readonly groupableFields = computed(() =>
    Object.entries(this.fields())
      .flatMap(([name, field]) =>
        field && isGroupableFieldType(field.type) ? [{ value: name, label: field.string }] : [],
      )
      .sort((left, right) => left.label.localeCompare(right.label)),
  );

  private readonly allColumns = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'list' && this.fieldsQuery.data()
      ? buildListColumns(arch, this.fields(), this.model())
      : [];
  });
  protected readonly optionalColumns = computed(() => this.allColumns().filter((column) => column.optional !== null));
  protected readonly shownOptional = computed(() =>
    this.optionalColumns()
      .filter((column) => (column.optional === 'show') !== this.state().shownOptionalColumns().includes(column.name))
      .map((column) => column.name),
  );
  protected readonly columns = computed(() =>
    this.allColumns().filter((column) => column.optional === null || this.shownOptional().includes(column.name)),
  );
  protected readonly skeletonColumnCount = computed(() => Math.max(this.columns().length, 3));
  protected readonly cardFields = computed<CardField[]>(() => {
    const arch = this.viewQuery.data()?.arch;
    if (!arch || this.viewType() !== 'kanban') {
      return [];
    }
    return buildCardFields(arch, this.fields());
  });
  /** Odoo's `create`, `edit` and `delete` of the list or kanban arch: New, archiving and deleting. */
  protected readonly capabilities = computed(() => ArchCapabilities.of(this.viewQuery.data()?.arch));
  protected readonly canCreate = computed(() => this.capabilities().create);
  protected readonly listArch = computed(() =>
    this.viewType() === 'list' ? (this.viewQuery.data()?.arch ?? null) : null,
  );
  /** Odoo's `editable="top"` or `"bottom"` on the list arch: rows and new records are edited in place. */
  protected readonly editing = computed(() => {
    const position = this.capabilities().editable;
    return position && this.viewType() === 'list' && this.capabilities().edit
      ? new ListEditing(position, () => this.actionContext().defaults())
      : null;
  });
  /** The buttons and links of the kanban arch's `<footer>`. */
  protected readonly cardButtons = computed<ArchElement[]>(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch && this.viewType() === 'kanban' ? buildCardButtons(arch) : [];
  });
  /** Odoo's `can_open="0"` (the Apps): a card opens its record only through its Module Info link. */
  protected readonly cardsOpen = computed(() => this.capabilities().open);
  /** The columns (with their image and what computed columns depend on, for in-place edits), or the card fields. */
  private readonly fieldNames = computed(() => {
    if (this.viewType() !== 'list') {
      return this.cardFields().map((entry) => entry.name);
    }
    const names = new Set<string>();
    for (const column of this.columns()) {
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
  });
  private readonly ready = computed(() => this.fieldNames().length > 0 && !this.searchViewQuery.isPending());

  /** The record this action was opened from (`/crisol/contacts/5/attachments`): the model of the breadcrumb before. */
  protected readonly activeRecord = computed(() => {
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
  protected readonly domain = computed(() =>
    this.state().domain(this.searchArch(), domainAnd([this.action().domain, this.activeDomain()])),
  );
  /** What the search finds before the search panel, whose counts follow it. */
  protected readonly panelBaseDomain = computed(() =>
    domainAnd([this.action().domain, this.activeDomain(), this.state().searchDomain(this.searchArch())]),
  );
  /** Attachments are added by uploading files, of the active record when there is one. */
  protected readonly acceptsUploads = computed(() => this.model() === AttachmentsButton.model);
  protected readonly uploading = signal(false);

  private readonly groupsQuery = injectQuery(() => {
    const groupBy = this.state().groupBy();
    return {
      ...this.recordApi.readGroupQuery(this.model(), {
        domain: this.domain(),
        groupby: groupBy?.groupBy ?? '',
        aggregates: this.columns()
          .filter((column) => column.aggregate !== null)
          .map((column) => column.name),
        context: this.searchContext.context(),
      }),
      enabled: groupBy !== null && this.ready(),
      meta: { errorDisplay: 'inline' },
    };
  });
  protected readonly grouping = computed(() =>
    this.state().groupBy() && !this.groupsQuery.isError() ? (this.groupsQuery.data() ?? null) : null,
  );
  private readonly ungrouped = computed(() => this.state().groupBy() === null || this.groupsQuery.isError());

  protected readonly recordsQuery = injectQuery(() => {
    const order = this.state().order();
    return {
      ...this.recordApi.searchReadQuery(this.model(), {
        domain: this.domain(),
        fields: this.fieldNames(),
        ...(order ? { order } : {}),
        limit: CollectionState.pageSize,
        offset: this.state().offset(),
        count_limit: CollectionState.countLimit,
        context: this.searchContext.context(),
      }),
      enabled: this.ready() && this.ungrouped(),
      meta: { errorDisplay: 'inline' },
    };
  });

  protected readonly records = computed(() => (this.ungrouped() ? (this.recordsQuery.data()?.records ?? []) : []));
  protected readonly recordIds = computed(() => this.records().map((record) => record.id));
  protected readonly total = computed(() => this.recordsQuery.data()?.total ?? 0);
  protected readonly totalLimited = computed(() => this.recordsQuery.data()?.total_limited ?? false);
  protected readonly setupError = computed(() => this.fieldsQuery.error() ?? this.viewQuery.error());
  protected readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      this.viewQuery.isPending() ||
      (this.ungrouped() ? this.recordsQuery.isPending() : this.groupsQuery.isPending()),
  );
  /** The action's help, the empty view's title and text. */
  protected readonly help = computed(() => parseActionHelp(this.action().help));
  protected readonly hasFacets = computed(() => this.state().facets(this.searchArch()).length > 0);
  protected readonly isEmpty = computed(() => {
    const grouping = this.grouping();
    return grouping ? grouping.groups.length === 0 : this.records().length === 0;
  });

  protected readonly selectionLabel = computed(() => {
    const count = this.selection.count();
    return this.transloco.translate(pluralKey('list.selected', count), { count });
  });

  protected readonly pagerLabel = computed(() => {
    const grouping = this.grouping();
    if (grouping) {
      return `1-${grouping.groups.length} / ${grouping.groups.length}`;
    }
    const total = this.total();
    const first = total === 0 ? 0 : this.state().offset() + 1;
    const last = this.state().offset() + CollectionState.pageSize;
    return this.totalLimited() ? `${first}-${last} / ${total}+` : `${first}-${Math.min(last, total)} / ${total}`;
  });

  protected readonly bulkActions = injectBulkActions({
    model: this.model,
    archivable: computed(() => this.fields()['active'] !== undefined && this.capabilities().edit),
    deletable: computed(() => this.capabilities().delete),
    selection: this.selection,
  });

  constructor() {
    this.searchContext.follow(computed(() => this.action().context));
    const screenTrail = inject(ScreenTrail);
    effect(() => {
      screenTrail.entries.set(this.trail());
    });
    effect(() => {
      this.domain();
      this.selection.clear();
    });
    effect(() => {
      const state = this.state();
      const favorites = this.favoritesQuery.data();
      if (!favorites || !this.searchViewQuery.isSuccess() || state.defaultFavoriteHandled()) {
        return;
      }
      state.defaultFavoriteHandled.set(true);
      if (state.facets(this.searchArch()).length > 0) {
        return;
      }
      const preferred = favorites.find((favorite) => favorite.isDefault && !favorite.shared);
      const fallback = favorites.find((favorite) => favorite.isDefault);
      const chosen = preferred ?? fallback;
      if (chosen) {
        state.applyFavorite(chosen);
      } else {
        state.applySearchDefaults(this.actionContext(), this.searchArch());
      }
    });
    effect(() => {
      if (this.groupsQuery.isError()) {
        this.toastStore.show('danger', this.transloco.translate('search.groupingFailed'));
      }
    });
  }

  /** Saves the current search under Favorites, for this action. */
  protected async saveFavorite(choice: FavoriteChoice): Promise<void> {
    const user = this.sessionStore.user();
    if (!user) {
      return;
    }
    try {
      await this.favoriteApi.save({
        ...choice,
        model: this.model(),
        actionId: this.action().id,
        domain: this.state().searchDomain(this.searchArch()),
        groupBy: this.state().groupBy()?.groupBy ?? null,
        userId: user.id,
      });
      await this.queryClient.invalidateQueries({ queryKey: FavoriteApi.queryKey(this.model(), this.action().id) });
      this.toastStore.show('success', this.transloco.translate('search.favoriteSaved'));
    } catch (error: unknown) {
      this.errorReporter.report(error);
    }
  }

  protected async removeFavorite(id: number): Promise<void> {
    try {
      await this.favoriteApi.remove(id);
      if (this.state().favorite()?.id === id) {
        this.state().favorite.set(null);
      }
      await this.queryClient.invalidateQueries({ queryKey: FavoriteApi.queryKey(this.model(), this.action().id) });
    } catch (error: unknown) {
      this.errorReporter.report(error);
    }
  }

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }

  protected retrySetup(): void {
    void this.fieldsQuery.refetch();
    void this.viewQuery.refetch();
  }

  protected movePage(step: number): void {
    const offset = this.state().offset() + step * CollectionState.pageSize;
    this.state().offset.set(Math.max(0, offset));
  }

  protected changeOrder(order: string): void {
    this.state().order.set(order);
    this.state().offset.set(0);
  }

  protected toggleOptionalColumn(columnName: string): void {
    this.state().shownOptionalColumns.update((names) =>
      names.includes(columnName) ? names.filter((name) => name !== columnName) : [...names, columnName],
    );
  }

  protected async upload(event: Event): Promise<void> {
    const input = event.target instanceof HTMLInputElement ? event.target : null;
    const files = input?.files ? [...input.files] : [];
    if (input) {
      input.value = '';
    }
    if (files.length === 0) {
      return;
    }
    this.uploading.set(true);
    try {
      const created = await this.contentApi.uploadAttachments(files, this.activeRecord());
      await this.mutations.refresh(this.model());
      this.toastStore.show(
        'success',
        this.transloco.translate(pluralKey('files.uploaded', created.length), { count: created.length }),
      );
    } catch (error: unknown) {
      this.errorReporter.report(error);
    } finally {
      this.uploading.set(false);
    }
  }

  protected openRecord(opening: RecordOpening): void {
    this.state().recordIds.set(opening.recordIds);
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), opening.recordId)),
    );
  }

  protected createRecord(): void {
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
