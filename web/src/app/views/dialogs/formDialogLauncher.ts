import { Dialog } from '@angular/cdk/dialog';
import { Injectable, inject } from '@angular/core';
import { firstValueFrom } from 'rxjs';
import { FormDialogOpener } from '../../core/actions/formDialogOpener';
import type { FormDialogRequest } from '../../core/actions/formDialogRequest';

/** The form dialog of `FormDialogOpener`, loaded on demand: forms are a lazy chunk. */
@Injectable()
export class FormDialogLauncher extends FormDialogOpener {
  private readonly dialog = inject(Dialog);

  async open(request: FormDialogRequest, keepOnNavigation: boolean): Promise<unknown> {
    const { FormDialog } = await import('./formDialog');
    const dialogRef = this.dialog.open<unknown, FormDialogRequest>(FormDialog, {
      data: request,
      ariaLabel: request.title,
      backdropClass: 'bg-overlay',
      closeOnNavigation: !keepOnNavigation,
    });
    return (await firstValueFrom(dialogRef.closed)) ?? null;
  }
}
