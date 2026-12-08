import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { Button } from '../button/button';
import { Dialog } from '../dialog/dialog';

export interface ConfirmDialogData {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  danger: boolean;
}

@Component({
  selector: 'crisol-confirm-dialog',
  imports: [Button, Dialog],
  template: `
    <crisol-dialog size="sm" [title]="data.title">
      <p class="m-0">{{ data.message }}</p>
      <ng-container dialogActions>
        <button
          crisol-button
          type="button"
          cdkFocusInitial
          [variant]="data.danger ? 'danger' : 'primary'"
          (click)="dialogRef.close(true)"
        >
          {{ data.confirmLabel }}
        </button>
        <button crisol-button type="button" (click)="dialogRef.close(false)">{{ data.cancelLabel }}</button>
      </ng-container>
    </crisol-dialog>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ConfirmDialog {
  protected readonly data = inject<ConfirmDialogData>(DIALOG_DATA);
  protected readonly dialogRef = inject<DialogRef<boolean>>(DialogRef);
}
