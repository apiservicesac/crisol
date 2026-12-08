import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { AddonOutlet } from '../views/shared/addonOutlet';
import { RegistryTokens } from '../core/registry/registryTokens';
import { InstalledAddons } from '../core/registry/installedAddons';
import { MenuTrigger } from '@angular/aria/menu';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../core/api/contentUrls';
import { ErrorReporter } from '../core/feedback/errorReporter';
import { RecordApi } from '../core/api/recordApi';
import { Viewport } from '../core/layout/viewport';
import { SessionStore } from '../core/session/sessionStore';
import { Avatar } from '../design/avatar/avatar';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import { MenuSeparator } from '../design/menu/menuSeparator';
import { NavEntry } from '../design/navEntry/navEntry';
import { ActionService } from '../core/actions/actionService';
import { CommandPaletteLauncher } from './commandPaletteLauncher';

@Component({
  selector: 'crisol-systray',
  imports: [AddonOutlet, Avatar, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, NavEntry, TranslocoPipe],
  template: `
    @for (item of items(); track item.name) {
      <crisol-addon-outlet [definition]="item" />
    }
    @if (sessionStore.company(); as company) {
      <span class="flex h-7.5 items-center px-2.25 whitespace-nowrap max-lg:hidden">{{ company.name }}</span>
    }
    @if (sessionStore.user(); as user) {
      <div class="relative">
        <button
          crisol-nav-entry
          type="button"
          ngMenuTrigger
          #trigger="ngMenuTrigger"
          class="px-0.75!"
          [active]="trigger.expanded()"
          [menu]="panel.menu"
          [attr.aria-label]="'shell.userMenu' | transloco"
        >
          <crisol-avatar size="lg" [name]="user.name" [src]="avatarUrl(user.id)" />
        </button>
        <crisol-menu-panel #panel align="end" (itemSelected)="choose($event)">
          @if (!viewport.isPhone()) {
            <crisol-menu-item value="shortcuts">
              {{ 'shell.shortcuts' | transloco }}
              <span class="ml-auto flex items-center gap-1 text-sm text-subtle"><kbd>Ctrl</kbd><kbd>K</kbd></span>
            </crisol-menu-item>
            <crisol-menu-separator />
          }
          <crisol-menu-item value="preferences">{{ 'shell.preferences' | transloco }}</crisol-menu-item>
          <crisol-menu-item value="logout">{{ 'shell.logout' | transloco }}</crisol-menu-item>
        </crisol-menu-panel>
      </div>
    }
  `,
  host: { class: 'ml-auto flex items-center gap-0.5 text-ink' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Systray {
  protected readonly sessionStore = inject(SessionStore);
  protected readonly viewport = inject(Viewport);
  private readonly paletteLauncher = inject(CommandPaletteLauncher);
  private readonly contentUrls = inject(ContentUrls);
  private readonly router = inject(Router);
  private readonly recordApi = inject(RecordApi);
  private readonly actionService = inject(ActionService);
  private readonly errorReporter = inject(ErrorReporter);

  private readonly addons = inject(InstalledAddons);
  private readonly registeredItems = (inject(RegistryTokens.systrayItems, { optional: true }) ?? []).flat();
  /** The icons the installed modules add, the highest sequence first (leftmost), as Odoo's navbar. */
  protected readonly items = computed(() =>
    this.addons.filter(this.registeredItems).sort((left, right) => right.sequence - left.sequence),
  );

  /** My Preferences: the dialog of the user's own preferences (Odoo's `res.users.action_get`). */
  private async openPreferences(): Promise<void> {
    await this.errorReporter.attempt(async () => {
      await this.actionService.run(await this.recordApi.call('res.users', 'action_get', []));
    });
  }

  /** The user's picture: the image of their contact, an initial avatar when it has none. */
  protected avatarUrl(userId: number): string {
    return this.contentUrls.image('res.users', userId, 'image_128', 128);
  }

  protected async choose(value: string | undefined): Promise<void> {
    if (value === 'shortcuts') {
      this.paletteLauncher.open();
    } else if (value === 'preferences') {
      await this.openPreferences();
    } else if (value === 'logout') {
      await this.sessionStore.logout();
      await this.router.navigateByUrl('/login');
    }
  }
}
