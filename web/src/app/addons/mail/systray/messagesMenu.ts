import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ContentUrls } from '../../../core/api/contentUrls';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { RecordLinks } from '../../../core/router/recordLinks';
import { Avatar } from '../../../design/avatar/avatar';
import { NavEntry } from '../../../design/navEntry/navEntry';
import { Popover } from '../../../design/popover/popover';
import { MailApi } from '../api/mailApi';
import type { InboxNotification } from '../api/inboxFeed';

/**
 * The systray's messages: the unread inbox notifications counted on the icon, and in its popover the latest ones
 * (author, record, time, a line of the message; an accent dot while unread), each opening its record, with the way
 * to the whole Inbox. Hidden without `mail`.
 */
@Component({
  selector: 'crisol-messages-menu',
  imports: [Avatar, NavEntry, Popover, RouterLink, TranslocoPipe],
  template: `
    @if (inbox.isSuccess()) {
      <div class="relative">
        <button
          crisol-nav-entry
          type="button"
          icon="messages"
          [iconOnly]="true"
          [expandable]="true"
          [badge]="unread()"
          [active]="open()"
          [attr.aria-label]="'mail.inboxUnread' | transloco: { count: unread() }"
          [attr.title]="'mail.messages' | transloco"
          (click)="open.set(!open())"
        ></button>
        <crisol-popover align="end" width="w-95" [label]="'mail.messages' | transloco" [(open)]="open">
          <div class="flex items-center gap-0.5 border-b border-line px-2.5 py-2">
            <span class="flex h-7 items-center rounded-md bg-hover-strong px-2.5 text-sm font-medium">{{
              'mail.inbox' | transloco
            }}</span>
            <a
              routerLink="/crisol/inbox"
              class="ml-auto flex h-7 items-center rounded-md px-1.5 text-sm text-accent hover:bg-hover"
              (click)="open.set(false)"
              >{{ 'mail.openInbox' | transloco }}</a
            >
          </div>
          @for (notification of latest(); track notification.id) {
            <button
              type="button"
              class="grid w-full grid-cols-[36px_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-0.5 border-b border-line
                px-3.5 py-2.5 text-left transition-colors duration-100 last:border-b-0 hover:bg-hover"
              (click)="visit(notification)"
            >
              <crisol-avatar class="row-span-2" size="2xl" [name]="author(notification)" [src]="avatar(notification)" />
              <b class="truncate font-medium"
                >{{ notification.record_name || author(notification) }}
                @if (!notification.is_read) {
                  <span class="ml-1.5 inline-block size-1.5 rounded-full bg-accent align-[2px]"></span>
                }
              </b>
              <time class="text-xs text-subtle" [attr.datetime]="notification.date">{{ when(notification.date) }}</time>
              <p class="col-span-2 col-start-2 m-0 truncate text-sm text-muted">
                {{ author(notification) }}: {{ notification.preview || '' }}
              </p>
            </button>
          } @empty {
            <p class="px-4 py-6 text-center text-sm text-muted">{{ 'mail.inboxEmpty' | transloco }}</p>
          }
        </crisol-popover>
      </div>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessagesMenu {
  private static readonly partnerModel = 'res.partner';
  private static readonly shownCount = 8;

  private readonly mailApi = inject(MailApi);
  private readonly contentUrls = inject(ContentUrls);
  private readonly recordLinks = inject(RecordLinks);
  private readonly dates = inject(DateTimeFormatter);
  private readonly router = inject(Router);
  protected readonly open = signal(false);
  protected readonly inbox = injectQuery(() => this.mailApi.inboxQuery());
  protected readonly unread = computed(() => this.inbox.data()?.unread ?? 0);
  protected readonly latest = computed(() =>
    (this.inbox.data()?.notifications ?? []).slice(0, MessagesMenu.shownCount),
  );

  protected author(notification: InboxNotification): string {
    return notification.author ? notification.author[1] : '—';
  }

  protected avatar(notification: InboxNotification): string | null {
    return notification.author
      ? this.contentUrls.image(MessagesMenu.partnerModel, notification.author[0], 'image_128', 128)
      : null;
  }

  protected when(date: string): string {
    return this.dates.dateTime(new Date(date));
  }

  protected visit(notification: InboxNotification): void {
    this.open.set(false);
    const recordUrl =
      notification.model && notification.res_id ? this.recordLinks.url(notification.model, notification.res_id) : null;
    const url = recordUrl ?? '/crisol/inbox';
    void this.router.navigateByUrl(url);
  }
}
