import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ContentUrls } from '../../core/api/contentUrls';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { MailApi } from '../../core/api/mailApi';
import type { InboxNotification } from '../../core/api/types/inboxFeed';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Avatar } from '../../design/avatar/avatar';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { Icon } from '../../design/icon/icon';
import { Skeleton } from '../../design/skeleton/skeleton';
import { ToastStore } from '../../design/toast/toastStore';
import { AppShell } from '../../shell/appShell';
import { RecordLinks } from '../../shell/router/recordLinks';

/**
 * The Inbox (`/crisol/inbox`), Odoo's Discuss Inbox as a plain page: the messages delivered to the user's inbox
 * (mentions, followed records, assigned activities), newest first, each linked to its record, marked read one by one
 * or all at once.
 */
@Component({
  selector: 'crisol-inbox-page',
  imports: [AppShell, Avatar, Button, EmptyState, Icon, RouterLink, Skeleton, TranslocoPipe],
  templateUrl: './inboxPage.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InboxPage {
  static readonly partnerModel = 'res.partner';

  private readonly mailApi = inject(MailApi);
  private readonly contentUrls = inject(ContentUrls);
  private readonly recordLinks = inject(RecordLinks);
  private readonly fieldFormatter = inject(FieldFormatter);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  protected readonly inbox = injectQuery(() => this.mailApi.inboxQuery());
  protected readonly notifications = computed(() => this.inbox.data()?.notifications ?? []);
  protected readonly unread = computed(() => this.inbox.data()?.unread ?? 0);

  protected authorName(notification: InboxNotification): string {
    return notification.author ? notification.author[1] : '—';
  }

  protected authorAvatar(notification: InboxNotification): string | null {
    return notification.author
      ? this.contentUrls.image(InboxPage.partnerModel, notification.author[0], 'image_128', 128)
      : null;
  }

  protected recordUrl(notification: InboxNotification): string | null {
    return notification.model && notification.res_id
      ? this.recordLinks.url(notification.model, notification.res_id)
      : null;
  }

  protected when(date: string): string {
    return this.fieldFormatter.formatDateTime(new Date(date));
  }

  protected async markRead(notificationId: number): Promise<void> {
    await this.run(() => this.mailApi.markRead([notificationId]));
  }

  protected async markAllRead(): Promise<void> {
    await this.run(() => this.mailApi.markRead([]));
  }

  private async run(change: () => Promise<void>): Promise<void> {
    try {
      await change();
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }
}
