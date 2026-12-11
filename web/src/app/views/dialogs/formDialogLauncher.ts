import { Injectable, inject } from '@angular/core';
import { FormDialogOpener } from '../../core/actions/formDialogOpener';
import type { FormDialogRequest } from '../../core/actions/formDialogRequest';
import { DialogService } from '../../design/dialog/dialogService';

@Injectable()
export class FormDialogLauncher extends FormDialogOpener {
  private readonly dialogs = inject(DialogService);

  async open(request: FormDialogRequest, keepOnNavigation: boolean): Promise<unknown> {
    const { FormDialog } = await import('./formDialog');
    return this.dialogs.open<unknown, FormDialogRequest>(FormDialog, {
      label: request.title,
      data: request,
      keepOnNavigation,
    });
  }
}
