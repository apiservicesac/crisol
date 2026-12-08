import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { FieldPresentation } from '../../../core/format/fieldPresentation';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../../../core/api/contentUrls';
import type { ThreadMessage, TrackingChange } from '../api/threadData';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { Avatar } from '../../../design/avatar/avatar';
import { Icon } from '../../../design/icon/icon';
import type { IconName } from '../../../design/icon/iconSet';
import { MimetypeIcon } from '../../../design/icon/mimetypeIcon';
import { TrackingValue } from './trackingValue';

/**
 * One message of the chatter, as Odoo 19 draws it: the author's avatar and name, the time, a Note mark on internal
 * notes, the body (sanitized by the server) in a bubble for discussions, each tracked change as old → new (field),
 * and the attached files.
 */
@Component({
  selector: 'crisol-thread-message-item',
  imports: [Avatar, Icon, TranslocoPipe],
  templateUrl: './threadMessageItem.html',
  host: { class: 'grid grid-cols-[32px_minmax(0,1fr)] gap-2.5 py-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ThreadMessageItem {
  static readonly partnerModel = 'res.partner';
  static readonly commentType = 'comment';

  private readonly contentUrls = inject(ContentUrls);
  private readonly fieldFormatter = inject(FieldFormatter);
  private readonly dates = inject(DateTimeFormatter);
  readonly message = input.required<ThreadMessage>();

  protected readonly authorName = computed(() => {
    const message = this.message();
    return message.author ? message.author[1] : message.email_from || '—';
  });
  protected readonly isNote = computed(
    () => this.message().is_note && this.message().message_type === ThreadMessageItem.commentType,
  );
  /** Messages written by people show in a bubble; notes and system messages do not. */
  protected readonly bubble = computed(
    () => this.message().message_type === ThreadMessageItem.commentType && !this.message().is_note,
  );
  protected readonly time = computed(() => this.dates.timeOfDay(new Date(this.message().date)));
  protected readonly fullDate = computed(() => this.dates.dateTime(new Date(this.message().date)));

  protected display(value: TrackingChange['old_value'], fieldType: string): string {
    return this.fieldFormatter.format(
      TrackingValue.trackedFieldValue(value, fieldType),
      new FieldPresentation({ type: TrackingValue.trackedFieldType(fieldType), string: '' }),
    );
  }

  protected authorAvatar(partnerId: number): string {
    return this.contentUrls.image(ThreadMessageItem.partnerModel, partnerId, 'image_128', 128);
  }

  protected attachmentUrl(attachmentId: number): string {
    return this.contentUrls.attachment(attachmentId);
  }

  protected fileIcon(mimetype: string | false): IconName {
    return MimetypeIcon.mimetypeIcon(mimetype || '');
  }
}
