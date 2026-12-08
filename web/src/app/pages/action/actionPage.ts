import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { pluralKey } from '../../core/i18n/pluralKey';
import { Viewport } from '../../core/layout/viewport';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ScreenTrail } from '../../core/router/screenTrail';
import { Button } from '../../design/button/button';
import { IconButton } from '../../design/iconButton/iconButton';
import { AttachmentsButton } from '../../views/chatter/attachmentsButton';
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
import { ListSelection } from '../../views/list/listSelection';
import type { RecordOpening } from '../../views/list/listView';
import { ActionSearchContext } from '../../views/search/actionSearchContext';
import { FavoritesController } from '../../views/search/favoritesController';
import { SearchBar } from '../../views/search/searchBar';
import { SearchPanel } from '../../views/search/searchPanel';

/**
 * The window action on top of the stack shown as a list or kanban: its control panel (New, breadcrumbs, gear and
 * print menus, search, pager, view switcher) over the records `CollectionController` reads.
 */
@Component({
  selector: 'crisol-action-page',
  imports: [
    AttachmentUploadButton,
    Breadcrumbs,
    Button,
    CollectionBody,
    ControlPanel,
    GearMenu,
    IconButton,
    Pager,
    PrintMenu,
    SearchBar,
    SearchPanel,
    TranslocoPipe,
    ViewSwitcher,
  ],
  templateUrl: './actionPage.html',
  providers: [ActionSearchContext, CollectionController, FavoritesController, ScreenTrail],
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActionPage {
  protected readonly viewport = inject(Viewport);
  protected readonly collection = inject(CollectionController);
  protected readonly favorites = inject(FavoritesController);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);

  /** The resolved breadcrumb stack; its last entry is this action without a record. */
  readonly trail = input.required<ResolvedStackEntry[]>();

  protected readonly selection = new ListSelection();
  /** The selected records, which the Print menu prints. */
  protected readonly selectedIds = computed(() => [...this.selection.ids()]);
  protected readonly phoneSearchOpen = signal(false);
  protected readonly breadcrumbs = injectTrailBreadcrumbs(
    this.trail,
    computed(() => this.collection.action().name),
  );
  /** Attachments are added by uploading files, of the active record when there is one. */
  protected readonly acceptsUploads = computed(() => this.collection.model() === AttachmentsButton.model);
  protected readonly selectionLabel = computed(() => {
    const count = this.selection.count();
    return this.transloco.translate(pluralKey('list.selected', count), { count });
  });
  protected readonly bulkActions = injectBulkActions({
    model: this.collection.model,
    archivable: computed(() => this.collection.fields()['active'] !== undefined && this.collection.capabilities().edit),
    deletable: computed(() => this.collection.capabilities().delete),
    selection: this.selection,
  });

  constructor() {
    this.collection.follow(this.trail);
    const screenTrail = inject(ScreenTrail);
    effect(() => {
      screenTrail.entries.set(this.trail());
    });
    effect(() => {
      this.collection.domain();
      this.selection.clear();
    });
  }

  protected openRecord(opening: RecordOpening): void {
    this.collection.state().recordIds.set(opening.recordIds);
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), opening.recordId)),
    );
  }

  protected createRecord(): void {
    const editing = this.collection.editing();
    if (editing && !this.collection.grouping() && !this.viewport.isPhone()) {
      void editing.edit('new');
      return;
    }
    void this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), CrisolUrl.newRecord)),
    );
  }
}
