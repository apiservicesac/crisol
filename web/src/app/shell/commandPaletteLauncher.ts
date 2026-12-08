import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { DialogService } from '../design/dialog/dialogService';
import { CommandPalette } from './commandPalette';

@Injectable({ providedIn: 'root' })
export class CommandPaletteLauncher {
  private readonly dialogs = inject(DialogService);
  private readonly transloco = inject(TranslocoService);

  /** Opens the palette, searching `query` already (the home's typing). */
  open(query = ''): void {
    if (this.dialogs.isOpen(CommandPalette)) {
      return;
    }
    void this.dialogs.open(CommandPalette, {
      label: this.transloco.translate('palette.title'),
      data: query,
      placement: 'raised',
    });
  }
}
