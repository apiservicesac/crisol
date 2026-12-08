import { Overlay } from '@angular/cdk/overlay';
import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { DialogService } from '../design/dialog/dialogService';
import { CommandPalette } from './commandPalette';

@Injectable({ providedIn: 'root' })
export class CommandPaletteLauncher {
  private readonly dialogs = inject(DialogService);
  private readonly overlay = inject(Overlay);
  private readonly transloco = inject(TranslocoService);

  open(): void {
    if (this.dialogs.isOpen(CommandPalette)) {
      return;
    }
    void this.dialogs.open(CommandPalette, {
      label: this.transloco.translate('palette.title'),
      positionStrategy: this.overlay.position().global().centerHorizontally().top('12vh'),
    });
  }
}
