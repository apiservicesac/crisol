import { Dialog as CdkDialog } from '@angular/cdk/dialog';
import { Overlay } from '@angular/cdk/overlay';
import { Injectable, inject, type Type } from '@angular/core';
import { firstValueFrom } from 'rxjs';

export interface DialogOptions<Data> {
  label: string;
  data?: Data;
  keepOnNavigation?: boolean;
  placement?: 'top' | 'raised';
}

@Injectable({ providedIn: 'root' })
export class DialogService {
  private static readonly topOffsets = { top: '48px', raised: 'calc(48px + 8vh)' };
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

  anyOpen(): boolean {
    return this.dialog.openDialogs.length > 0;
  }

  isOpen(component: Type<unknown>): boolean {
    return this.dialog.openDialogs.some((dialogRef) => dialogRef.componentInstance instanceof component);
  }
}
