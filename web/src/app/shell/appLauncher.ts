import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { Viewport } from '../core/layout/viewport';
import { MenuStore } from '../core/menus/menuStore';
import { AppTile } from '../design/appTile/appTile';
import { DialogService } from '../design/dialog/dialogService';
import { EmptyState } from '../design/emptyState/emptyState';
import { Skeleton } from '../design/skeleton/skeleton';
import { CommandPaletteLauncher } from './commandPaletteLauncher';

/**
 * Odoo 20's home menu: the apps in rows of six in an 850 px column. Typing anywhere opens the command palette on the
 * typed text, as Odoo opens its menu search; phones get a visible search field instead.
 */
@Component({
  selector: 'crisol-app-launcher',
  imports: [AppTile, EmptyState, RouterLink, Skeleton, TranslocoPipe],
  templateUrl: './appLauncher.html',
  host: { class: 'block', '(document:keydown)': 'searchOnTyping($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppLauncher {
  protected readonly menuStore = inject(MenuStore);
  protected readonly viewport = inject(Viewport);
  private readonly paletteLauncher = inject(CommandPaletteLauncher);
  private readonly dialogs = inject(DialogService);

  protected searchMenus(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.paletteLauncher.open(event.target.value);
      event.target.value = '';
    }
  }

  protected searchOnTyping(event: KeyboardEvent): void {
    const typing = event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey;
    const editing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
    if (typing && !editing && event.key !== ' ' && !this.dialogs.anyOpen()) {
      event.preventDefault();
      this.paletteLauncher.open(event.key);
    }
  }
}
