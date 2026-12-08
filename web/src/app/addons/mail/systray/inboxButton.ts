import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import { Icon } from '../../../design/icon/icon';

/** The systray's messages: how many inbox notifications are unread, opening the Inbox. Hidden without `mail`. */
@Component({
  selector: 'crisol-inbox-button',
  imports: [Icon, RouterLink, TranslocoPipe],
  template: `
    @if (inbox.isSuccess()) {
      <a
        routerLink="/crisol/inbox"
        class="flex h-6.5 items-center rounded-md px-1 hover:bg-sunken"
        [attr.aria-label]="'mail.inboxUnread' | transloco: { count: unread() }"
        [attr.title]="'mail.inbox' | transloco"
      >
        <crisol-icon name="messages" [size]="18" />
        @if (unread() > 0) {
          <span
            class="-mr-2 -translate-x-[0.2em] -translate-y-[48%] rounded-full bg-badge px-1 py-0.5 text-[0.7em] leading-none text-on-accent"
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
