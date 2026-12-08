import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ActionService } from '../../core/actions/actionService';
import { RecordApi } from '../../core/api/recordApi';
import type { WindowAction } from '../../core/api/types/menuItem';
import type { Many2oneValue } from '../../core/api/types/recordValues';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { Button } from '../../design/button/button';
import { Dialog } from '../../design/dialog/dialog';
import { CollectionController } from '../collection/collectionController';
import { Pager } from '../controlPanel/pager';
import type { RecordOpening } from '../list/listView';
import { ListView } from '../list/listView';
import { ListSkeleton } from '../list/listSkeleton';
import { ActionSearchContext } from '../search/actionSearchContext';
import { SearchBar } from '../search/searchBar';
import type { SelectRecordRequest } from './selectRecordRequest';

/**
 * Search more…: the related model's list in a dialog, with its search pill (facets, filters, grouping) and pager.
 * A click picks a record; for a many2many the rows are checked and Select picks them all. New opens the model's
 * form in a dialog over it and picks the record it saves.
 */
@Component({
  selector: 'crisol-select-record-dialog',
  imports: [Button, Dialog, ListSkeleton, ListView, Pager, SearchBar, TranslocoPipe],
  providers: [ActionSearchContext, CollectionController],
  templateUrl: './selectRecordDialog.html',
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectRecordDialog {
  /** Each dialog searches with a search state of its own, under an action of its own. */
  private static nextActionId = -1;

  protected readonly data = inject<SelectRecordRequest>(DIALOG_DATA);
  private readonly dialogRef = inject<DialogRef<Many2oneValue[] | null>>(DialogRef);
  private readonly recordApi = inject(RecordApi);
  private readonly actionService = inject(ActionService);
  private readonly transloco = inject(TranslocoService);
  protected readonly collection = inject(CollectionController);

  protected readonly multiple = this.data.multiple === true;
  protected readonly title = this.transloco.translate('autocomplete.searchMoreTitle', { field: this.data.title });
  protected readonly selectLabel = computed(() => {
    const count = this.collection.selection.count();
    return count > 0
      ? this.transloco.translate('autocomplete.selectCount', { count })
      : this.transloco.translate('autocomplete.select');
  });
  private readonly picking = signal(false);

  constructor() {
    const action: WindowAction = {
      id: SelectRecordDialog.nextActionId--,
      xml_id: false,
      path: '',
      name: this.data.title,
      model: this.data.model,
      view_modes: ['list'],
      domain: this.data.excludedIds?.length ? [['id', 'not in', [...this.data.excludedIds]]] : [],
      context: {},
      target: 'new',
      binding_model: false,
      help: false,
    };
    const entry: ResolvedStackEntry = { action, path: '', activeId: null, resId: null };
    this.collection.follow(signal([entry]));
    if (this.data.query.trim()) {
      this.collection.state().addFieldSearch({
        fieldName: 'name',
        label: this.transloco.translate('autocomplete.nameField'),
        text: this.data.query.trim(),
      });
    }
  }

  protected open(opening: RecordOpening): void {
    if (this.multiple) {
      this.collection.selection.toggle(opening.recordId, !this.collection.selection.has(opening.recordId));
      return;
    }
    void this.pick([opening.recordId]);
  }

  protected selectChecked(): void {
    void this.pick([...this.collection.selection.ids()]);
  }

  /** New: the model's form over this dialog; the record it saves is picked. */
  protected async create(): Promise<void> {
    const savedId = await this.actionService.openFormDialog({
      model: this.data.model,
      resId: null,
      title: this.data.title,
      context: {},
      viewXmlId: null,
      recordDialog: true,
    });
    if (typeof savedId === 'number') {
      await this.pick([savedId]);
    }
  }

  protected close(): void {
    this.dialogRef.close(null);
  }

  private async pick(ids: number[]): Promise<void> {
    if (this.picking() || ids.length === 0) {
      return;
    }
    this.picking.set(true);
    const records = await this.recordApi.read(this.data.model, ids, ['display_name']);
    this.dialogRef.close(
      ids.map((id): Many2oneValue => {
        const name = records.find((record) => record.id === id)?.['display_name'];
        return [id, typeof name === 'string' ? name : `#${String(id)}`];
      }),
    );
  }
}
