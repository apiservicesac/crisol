import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal } from '@angular/core';
import { PageTitle } from '../../core/router/pageTitle';
import { ContentApi } from '../../core/api/contentApi';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { PluralKey } from '../../core/i18n/pluralKey';
import { Viewport } from '../../core/layout/viewport';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ScreenTrail } from '../../core/router/screenTrail';
import { Button } from '../../design/button/button';
import { isIconName, type IconName } from '../../design/icon/iconSet';
import { Icon } from '../../design/icon/icon';
import { IconButton } from '../../design/iconButton/iconButton';
import { AttachmentUploadButton } from '../../views/collection/attachmentUploadButton';
import { CollectionBody } from '../../views/collection/collectionBody';
import { CollectionController } from '../../views/collection/collectionController';
import { Breadcrumbs } from '../../views/controlPanel/breadcrumbs';
import { ControlPanel } from '../../views/controlPanel/controlPanel';
import { GearMenu } from '../../views/controlPanel/gearMenu';
import { Pager } from '../../views/controlPanel/pager';
import { PrintMenu } from '../../views/controlPanel/printMenu';
import { injectTrailBreadcrumbs } from '../../views/controlPanel/trailBreadcrumbs';
import { ViewSwitcher } from '../../views/controlPanel/viewSwitcher';
import { injectBulkActions } from '../../views/list/bulkActions';
import { ActionSearchContext } from '../../views/search/actionSearchContext';
import { FavoritesController } from '../../views/search/favoritesController';
import { SearchBar } from '../../views/search/searchBar';
import { SearchPanel } from '../../views/search/searchPanel';
import { ScreenReadiness } from '../../views/shared/screenReadiness';
import { ScreenLoads } from '../../views/shared/screenLoads';

/**
 * The window action on top of the stack shown as a list or kanban: its control panel (New, breadcrumbs, gear and
 * print menus, search, pager, view switcher) over the records `CollectionController` reads.
 */
@Component({
  selector: 'crisol-action-page',
  imports: [
    NgTemplateOutlet,
    AttachmentUploadButton,
    Breadcrumbs,
    Button,
    CollectionBody,
    ControlPanel,
    GearMenu,
    Icon,
    IconButton,
    Pager,
    PrintMenu,
    SearchBar,
    SearchPanel,
    TranslocoPipe,
    ViewSwitcher,
  ],
  templateUrl: './actionPage.html',
  providers: [ActionSearchContext, CollectionController, FavoritesController, ScreenLoads, ScreenTrail],
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActionPage {
  protected readonly viewport = inject(Viewport);
  protected readonly collection = inject(CollectionController);
  protected readonly favorites = inject(FavoritesController);
  private readonly transloco = inject(TranslocoService);

  /** The resolved breadcrumb stack; its last entry is this action without a record. */
  readonly trail = input.required<ResolvedStackEntry[]>();
  /** The records, views and breadcrumbs have loaded: the screen can show complete. */
  readonly screenReady = output();

  /** The selected records, which the Print menu prints. */
  protected readonly selectedIds = computed(() => [...this.collection.selection.ids()]);
  protected readonly phoneSearchOpen = signal(false);
  protected readonly breadcrumbs = injectTrailBreadcrumbs(
    this.trail,
    computed(() => this.collection.action().name),
  );
  /** Attachments are added by uploading files, of the active record when there is one. */
  protected readonly acceptsUploads = computed(() => this.collection.model() === ContentApi.attachmentModel);
  protected selectAll(): void {
    this.collection.selection.setMany(
      this.collection.records().map((record) => record.id),
      true,
    );
  }

  protected readonly selectionLabel = computed(() => {
    const count = this.collection.selection.count();
    return this.transloco.translate(PluralKey.pluralKey('list.selected', count), { count });
  });
  protected readonly bulkActions = injectBulkActions({
    model: this.collection.model,
    archivable: computed(() => this.collection.fields()['active'] !== undefined && this.collection.capabilities().edit),
    deletable: computed(() => this.collection.capabilities().delete),
    selection: this.collection.selection,
  });

  constructor() {
    this.collection.follow(this.trail);
    ScreenReadiness.announce(
      computed(() => this.collection.settled() && this.breadcrumbs.loaded()),
      this.screenReady,
    );
    const pageTitle = inject(PageTitle);
    effect(() => {
      pageTitle.show(this.collection.action().name);
    });
    const screenTrail = inject(ScreenTrail);
    effect(() => {
      screenTrail.entries.set(this.trail());
    });
    effect(() => {
      this.collection.domain();
      this.collection.selection.clear();
    });
  }

  protected iconOf(name: string): IconName {
    return isIconName(name) ? name : 'list';
  }
}
