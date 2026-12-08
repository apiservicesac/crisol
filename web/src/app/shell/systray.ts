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
import { ThemeStore } from '../core/preferences/themeStore';
import { SessionStore } from '../core/session/sessionStore';
import { Avatar } from '../design/avatar/avatar';
import { Icon } from '../design/icon/icon';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import { MenuSeparator } from '../design/menu/menuSeparator';
import { ActionService } from '../core/actions/actionService';
import { MenuStore } from '../core/menus/menuStore';
import { ActionResolver } from '../core/router/actionResolver';

@Component({
  selector: 'crisol-systray',
  imports: [AddonOutlet, Avatar, Icon, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, TranslocoPipe],
  template: `
    @for (item of items(); track item.name) {
      <crisol-addon-outlet [definition]="item" />
    }
    @if (sessionStore.company(); as company) {
      <span class="hidden h-6.5 items-center px-1 sm:flex">{{ company.name }}</span>
    }
    @if (sessionStore.user(); as user) {
      <div class="relative">
        <button
          type="button"
          ngMenuTrigger
          class="flex rounded-md"
          [menu]="panel.menu"
          [attr.aria-label]="'shell.userMenu' | transloco"
        >
          <crisol-avatar [name]="user.name" [src]="avatarUrl(user.id)" />
        </button>
        <crisol-menu-panel #panel align="end" (itemSelected)="choose($event)">
          <div class="px-2.5 pt-1 pb-2">
            <p class="font-semibold">{{ user.name }}</p>
            <p class="text-sm text-muted">{{ user.login }}</p>
          </div>
          <crisol-menu-separator />
          <crisol-menu-item value="preferences"
            ><crisol-icon name="user" [size]="16" />{{ 'shell.preferences' | transloco }}</crisol-menu-item
          >
          @if (settingsUrl(); as url) {
            <crisol-menu-item [value]="url"
              ><crisol-icon name="gear" [size]="16" />{{ 'shell.settings' | transloco }}</crisol-menu-item
            >
          }
          <crisol-menu-item value="theme">
            <crisol-icon [name]="themeStore.dark() ? 'sun' : 'moon'" [size]="16" />
            <span class="flex-1 text-left">{{ 'shell.darkMode' | transloco }}</span>
            <span
              class="relative h-4 w-7 rounded-full transition-colors"
              [class]="themeStore.dark() ? 'bg-accent' : 'bg-line-strong'"
              aria-hidden="true"
            >
              <span
                class="absolute top-0.5 size-3 rounded-full bg-surface transition-[left]"
                [class]="themeStore.dark() ? 'left-3.5' : 'left-0.5'"
              ></span>
            </span>
          </crisol-menu-item>
          <crisol-menu-separator />
          <crisol-menu-item value="logout"
            ><crisol-icon name="logout" [size]="16" />{{ 'shell.logout' | transloco }}</crisol-menu-item
          >
        </crisol-menu-panel>
      </div>
    }
  `,
  host: { class: 'ml-auto flex items-center gap-px text-ink' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Systray {
  static readonly settingsAction = 'base.action_general_configuration';
  protected readonly sessionStore = inject(SessionStore);
  protected readonly themeStore = inject(ThemeStore);
  private readonly contentUrls = inject(ContentUrls);
  private readonly menuStore = inject(MenuStore);
  private readonly actionResolver = inject(ActionResolver);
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

  /** General Settings, for administrators: the settings action when they may open it. */
  protected readonly settingsUrl = computed(() => {
    const settings = this.actionResolver.byXmlId(Systray.settingsAction);
    return settings ? this.menuStore.actionUrl(settings) : null;
  });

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
    if (value === 'theme') {
      this.themeStore.toggle();
    } else if (value === 'preferences') {
      await this.openPreferences();
    } else if (value === 'logout') {
      await this.sessionStore.logout();
      await this.router.navigateByUrl('/login');
    } else if (value) {
      await this.router.navigateByUrl(value);
    }
  }
}
