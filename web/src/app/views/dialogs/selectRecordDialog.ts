import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import type { Many2oneValue } from '../../core/api/types/recordValues';
import { Button } from '../../design/button/button';
import { SearchBox } from '../../design/searchBox/searchBox';
import { SearchInput } from '../../design/searchBox/searchInput';
import { Skeleton } from '../../design/skeleton/skeleton';
import type { SelectRecordRequest } from './selectRecordRequest';

/** Odoo's Search More...: the records of the related model, searched by name, to pick one for a many2one. */
@Component({
  selector: 'crisol-select-record-dialog',
  imports: [Button, SearchBox, SearchInput, Skeleton, TranslocoPipe],
  templateUrl: './selectRecordDialog.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectRecordDialog {
  /** As many records as Odoo's Search More list shows on its first page. */
  private static readonly limit = 80;
  protected readonly data = inject<SelectRecordRequest>(DIALOG_DATA);
  protected readonly dialogRef = inject<DialogRef<Many2oneValue | null>>(DialogRef);
  private readonly recordApi = inject(RecordApi);

  protected readonly query = signal(this.data.query);
  protected readonly search = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(this.data.model, this.query(), SelectRecordDialog.limit),
    meta: { errorDisplay: 'inline' },
  }));

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.query.set(event.target.value);
    }
  }
}
