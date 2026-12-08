import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import { Icon } from '../../../design/icon/icon';

/** The systray's bell: how many inbox notifications are unread, opening the Inbox. Hidden without `mail`. */
@Component({
  selector: 'crisol-inbox-button',
  imports: [Icon, RouterLink, TranslocoPipe],
  template: `
    @if (inbox.isSuccess()) {
      <a
        routerLink="/crisol/inbox"
        class="relative grid size-8 place-items-center rounded-md hover:bg-sunken hover:text-ink"
        [attr.aria-label]="'mail.inboxUnread' | transloco: { count: unread() }"
        [attr.title]="'mail.inbox' | transloco"
      >
        <crisol-icon name="bell" [size]="18" />
        @if (unread() > 0) {
          <span
            class="absolute -top-0.5 -right-0.5 grid h-4 min-w-4 place-items-center rounded-full bg-badge px-1 text-2xs font-semibold text-on-accent"
            >{{ unread() }}</span
          >
        }
      </a>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InboxButton {
  private readonly mailApi = inject(MailApi);
  protected readonly inbox = injectQuery(() => this.mailApi.inboxQuery());
  protected readonly unread = computed(() => this.inbox.data()?.unread ?? 0);
}
