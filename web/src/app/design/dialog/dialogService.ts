import { Dialog as CdkDialog, type DialogConfig } from '@angular/cdk/dialog';
import { Injectable, inject, type Type } from '@angular/core';
import { firstValueFrom } from 'rxjs';

/** What a dialog opens with: its accessible name and data, and whether it outlives a navigation. */
export interface DialogOptions<Data> {
  label: string;
  data?: Data;
  /** The dialog stays while the page behind it changes (a wizard opened from the menus). */
  keepOnNavigation?: boolean;
  /** A position other than the centre (the command palette near the top). */
  positionStrategy?: DialogConfig['positionStrategy'];
}

/** Opens every modal of the client the same way, over the overlay backdrop; resolves to what it closed with. */
@Injectable({ providedIn: 'root' })
export class DialogService {
  private readonly dialog = inject(CdkDialog);

  async open<Result, Data = unknown>(component: Type<unknown>, options: DialogOptions<Data>): Promise<Result | null> {
    const dialogRef = this.dialog.open<Result, Data>(component, {
      ariaLabel: options.label,
      backdropClass: 'bg-overlay',
      closeOnNavigation: !options.keepOnNavigation,
      ...(options.data === undefined ? {} : { data: options.data }),
      ...(options.positionStrategy ? { positionStrategy: options.positionStrategy } : {}),
    });
    return (await firstValueFrom(dialogRef.closed)) ?? null;
  }

  /** Whether any dialog is open. */
  anyOpen(): boolean {
    return this.dialog.openDialogs.length > 0;
  }

  /** Whether a dialog of this component is open. */
  isOpen(component: Type<unknown>): boolean {
    return this.dialog.openDialogs.some((dialogRef) => dialogRef.componentInstance instanceof component);
  }
}
