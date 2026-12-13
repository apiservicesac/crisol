import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { FieldPresentation } from '../../../core/format/fieldPresentation';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../../../core/api/contentUrls';
import type { ThreadMessage } from '../api/threadMessage';
import type { TrackingChange } from '../api/trackingChange';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { Avatar } from '../../../design/avatar/avatar';
import { Icon } from '../../../design/icon/icon';
import type { IconName } from '../../../design/icon/iconSet';
import { MimetypeIcon } from '../../../design/icon/mimetypeIcon';
import { TrackingValue } from './trackingValue';

@Component({
  selector: 'crisol-thread-message-item',
  imports: [Avatar, Icon, TranslocoPipe],
  templateUrl: './threadMessageItem.html',
  host: {
    class:
      'grid grid-cols-[32px_minmax(0,1fr)] gap-x-2.5 rounded-md px-1.5 py-2 transition-colors duration-120 hover:bg-hover',
  },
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
  protected readonly bubble = this.isNote;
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
