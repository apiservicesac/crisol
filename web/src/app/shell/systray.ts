import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../core/api/contentUrls';
import { ErrorDescriber } from '../core/api/errorDescriber';
import { RecordApi } from '../core/api/recordApi';
import { SessionStore } from '../core/session/sessionStore';
import { Avatar } from '../design/avatar/avatar';
import { Icon } from '../design/icon/icon';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import { MenuSeparator } from '../design/menu/menuSeparator';
import { ToastStore } from '../core/feedback/toastStore';
import { ActionRunner } from '../core/actions/actionRunner';
import { ActivityMenu } from './activityMenu';
import { InboxButton } from './inboxButton';
import { MenuStore } from '../core/menus/menuStore';
import { ActionResolver } from '../core/router/actionResolver';

@Component({
  selector: 'crisol-systray',
  imports: [ActivityMenu, Avatar, Icon, InboxButton, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, TranslocoPipe],
  template: `
    <crisol-activity-menu />
    <crisol-inbox-button />
    @if (sessionStore.company(); as company) {
      <span class="hidden items-center gap-1.5 font-medium text-ink sm:flex">{{ company.name }}</span>
    }
    @if (sessionStore.user(); as user) {
      <div class="relative">
        <button
          type="button"
          ngMenuTrigger
          class="flex rounded-lg"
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
          <crisol-menu-item value="logout"
            ><crisol-icon name="logout" [size]="16" />{{ 'shell.logout' | transloco }}</crisol-menu-item
          >
        </crisol-menu-panel>
      </div>
    }
  `,
  host: { class: 'ml-auto flex items-center gap-3.5 text-muted' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Systray {
  static readonly settingsAction = 'base.action_general_configuration';
  protected readonly sessionStore = inject(SessionStore);
  private readonly contentUrls = inject(ContentUrls);
  private readonly menuStore = inject(MenuStore);
  private readonly actionResolver = inject(ActionResolver);
  private readonly router = inject(Router);
  private readonly recordApi = inject(RecordApi);
  private readonly actionRunner = inject(ActionRunner);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  /** General Settings, for administrators: the settings action when they may open it. */
  protected readonly settingsUrl = computed(() => {
    const settings = this.actionResolver.byXmlId(Systray.settingsAction);
    return settings ? this.menuStore.actionUrl(settings) : null;
  });

  /** My Preferences: the dialog of the user's own preferences (Odoo's `res.users.action_get`). */
  private async openPreferences(): Promise<void> {
    try {
      await this.actionRunner.run(await this.recordApi.call('res.users', 'action_get', []));
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }

  /** The user's picture: the image of their contact, an initial avatar when it has none. */
  protected avatarUrl(userId: number): string {
    return this.contentUrls.image('res.users', userId, 'image_128', 128);
  }

  protected async choose(value: string | undefined): Promise<void> {
    if (value === 'preferences') {
      await this.openPreferences();
    } else if (value === 'logout') {
      await this.sessionStore.logout();
      await this.router.navigateByUrl('/login');
    } else if (value) {
      await this.router.navigateByUrl(value);
    }
  }
}
