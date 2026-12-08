import { Injectable, inject } from '@angular/core';
import { DialogService } from '../dialog/dialogService';
import { ConfirmDialog, type ConfirmDialogData } from './confirmDialog';

@Injectable({ providedIn: 'root' })
export class Confirmation {
  private readonly dialogs = inject(DialogService);

  async ask(data: ConfirmDialogData): Promise<boolean> {
    return (
      (await this.dialogs.open<boolean, ConfirmDialogData>(ConfirmDialog, {
        label: data.title,
        data,
        placement: 'raised',
      })) === true
    );
  }
}
