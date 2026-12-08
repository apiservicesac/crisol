import { Dialog as CdkDialog } from '@angular/cdk/dialog';
import { Overlay } from '@angular/cdk/overlay';
import { Injectable, inject, type Type } from '@angular/core';
import { firstValueFrom } from 'rxjs';

/** What a dialog opens with: its accessible name and data, and whether it outlives a navigation. */
export interface DialogOptions<Data> {
  label: string;
  data?: Data;
  /** The dialog stays while the page behind it changes (a wizard opened from the menus). */
  keepOnNavigation?: boolean;
  /** How far from the top it opens: 48 pixels, or `raised` lower (a confirmation, the command palette). */
  placement?: 'top' | 'raised';
}

/**
 * Opens every modal of the client the same way, over the overlay backdrop, 48 pixels from the top (more for a small
 * one); resolves to what it closed with.
 */
@Injectable({ providedIn: 'root' })
export class DialogService {
  private static readonly topOffsets = { top: '48px', raised: 'calc(48px + 8vh)' };
  /** The focus on opening: the element marked for it, else the first field, else the first button. */
  private static readonly initialFocus =
    '[cdkFocusInitial], input:not([type=hidden]):not([disabled]), textarea:not([disabled]), button[crisol-button]';

  private readonly dialog = inject(CdkDialog);
  private readonly overlay = inject(Overlay);

  async open<Result, Data = unknown>(component: Type<unknown>, options: DialogOptions<Data>): Promise<Result | null> {
    const dialogRef = this.dialog.open<Result, Data>(component, {
      ariaLabel: options.label,
      backdropClass: 'bg-overlay',
      closeOnNavigation: !options.keepOnNavigation,
      ...(options.data === undefined ? {} : { data: options.data }),
      maxHeight: 'calc(100vh - 48px)',
      autoFocus: DialogService.initialFocus,
      positionStrategy: this.overlay
        .position()
        .global()
        .centerHorizontally()
        .top(DialogService.topOffsets[options.placement ?? 'top']),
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
