import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ContentApi } from '../../../core/api/contentApi';
import { ContentUrls } from '../../../core/api/contentUrls';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { MailApi } from '../api/mailApi';
import { RecordApi } from '../../../core/api/recordApi';
import type { NameSearchResult } from '../../../core/api/types/nameSearchResult';
import type { UploadedAttachment } from '../../../core/api/types/uploadedAttachment';
import { PluralKey } from '../../../core/i18n/pluralKey';
import { Avatar } from '../../../design/avatar/avatar';
import { Button } from '../../../design/button/button';
import { Icon } from '../../../design/icon/icon';
import { IconButton } from '../../../design/iconButton/iconButton';
import type { IconName } from '../../../design/icon/iconSet';
import { MimetypeIcon } from '../../../design/icon/mimetypeIcon';
import { Input } from '../../../design/input/input';
import { SessionStore } from '../../../core/session/sessionStore';
import { MessageBody } from './messageBody';
import { MailComposerDialog, type MailComposerRequest } from './mailComposerDialog';
import { DialogService } from '../../../design/dialog/dialogService';
import { TranslocoService } from '@jsverse/transloco';
import { type MentionQuery } from './mentionQuery';
import { MentionFinder } from './mentionFinder';

@Component({
  selector: 'crisol-chatter-composer',
  imports: [Avatar, Button, Icon, IconButton, Input, TranslocoPipe],
  templateUrl: './chatterComposer.html',
  host: { class: 'grid grid-cols-[32px_minmax(0,1fr)] gap-x-2.5 animate-pop-in' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChatterComposer {
  static readonly partnerModel = 'res.partner';

  private readonly mailApi = inject(MailApi);
  private readonly recordApi = inject(RecordApi);
  private readonly contentApi = inject(ContentApi);
  private readonly contentUrls = inject(ContentUrls);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly dialogs = inject(DialogService);
  private readonly transloco = inject(TranslocoService);
  protected readonly sessionStore = inject(SessionStore);

  readonly model = input.required<string>();
  readonly recordId = input.required<number>();
  readonly note = input(false);
  readonly followerCount = input(0);
  readonly posted = output();
  readonly cancelled = output();

  protected readonly text = signal('');
  protected readonly mention = signal<MentionQuery | null>(null);
  protected readonly highlighted = signal(0);
  protected readonly attachments = signal<UploadedAttachment[]>([]);
  protected readonly uploading = signal(false);
  protected readonly sending = signal(false);
  protected readonly pluralKey = (key: string, count: number): string => PluralKey.pluralKey(key, count);
  private readonly mentions = new Map<number, string>();

  protected readonly suggestions = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(ChatterComposer.partnerModel, this.mention()?.query ?? ''),
    enabled: this.mention() !== null,
  }));
  protected readonly canSend = computed(() => this.text().trim() !== '' || this.attachments().length > 0);

  protected typed(editor: HTMLTextAreaElement): void {
    this.text.set(editor.value);
    this.mention.set(MentionFinder.findMentionQuery(editor.value, editor.selectionStart));
    this.highlighted.set(0);
  }

  protected keyPressed(event: KeyboardEvent, editor: HTMLTextAreaElement): void {
    const suggestions = this.mention() === null ? [] : (this.suggestions.data() ?? []);
    if (suggestions.length > 0 && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : suggestions.length - 1;
      this.highlighted.update((index) => (index + step) % suggestions.length);
    } else if (suggestions.length > 0 && (event.key === 'Enter' || event.key === 'Tab')) {
      const partner = suggestions[this.highlighted()];
      if (partner) {
        event.preventDefault();
        this.choose(partner, editor);
      }
    } else if (event.key === 'Escape') {
      if (this.mention() === null) {
        this.cancelled.emit();
      }
      this.mention.set(null);
    } else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      void this.send();
    }
  }

  protected choose(partner: NameSearchResult, editor: HTMLTextAreaElement): void {
    const mention = this.mention();
    if (mention === null) {
      return;
    }
    const inserted = MentionFinder.insertMention(editor.value, mention, partner[1]);
    this.mentions.set(partner[0], partner[1]);
    editor.value = inserted.text;
    editor.setSelectionRange(inserted.caret, inserted.caret);
    editor.focus();
    this.text.set(inserted.text);
    this.mention.set(null);
  }

  protected startMention(editor: HTMLTextAreaElement): void {
    const caret = editor.selectionStart;
    const before = editor.value.slice(0, caret);
    const prefix = before === '' || before.endsWith(' ') || before.endsWith('\n') ? '@' : ' @';
    editor.setRangeText(prefix, caret, caret, 'end');
    editor.focus();
    this.typed(editor);
  }

  protected async attach(picker: HTMLInputElement): Promise<void> {
    const files = [...(picker.files ?? [])];
    picker.value = '';
    if (files.length === 0) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      const uploaded = await this.contentApi.uploadAttachments(files, { model: this.model(), id: this.recordId() });
      this.attachments.update((current) => [...current, ...uploaded]);
    }, this.uploading);
  }

  protected removeAttachment(attachmentId: number): void {
    this.attachments.update((current) => current.filter((attachment) => attachment.id !== attachmentId));
  }

  protected async send(): Promise<void> {
    if (!this.canSend() || this.sending()) {
      return;
    }
    this.sending.set(true);
    try {
      await this.mailApi.postMessage(this.model(), this.recordId(), {
        body: MessageBody.composeMessageBody(this.text()),
        note: this.note(),
        partnerIds: MessageBody.mentionedPartners(this.text(), this.mentions),
        attachmentIds: this.attachments().map((attachment) => attachment.id),
      });
      this.text.set('');
      this.attachments.set([]);
      this.mentions.clear();
      this.posted.emit();
    } catch (error) {
      this.errorReporter.report(error);
    } finally {
      this.sending.set(false);
    }
  }

  protected async expand(): Promise<void> {
    const recipients = [...this.mentions].filter(([, name]) => this.text().includes(`@${name}`));
    const request: MailComposerRequest = {
      model: this.model(),
      recordId: this.recordId(),
      text: this.text(),
      attachments: this.attachments(),
      recipients,
    };
    const sent = await this.dialogs.open<boolean, MailComposerRequest>(MailComposerDialog, {
      label: this.transloco.translate('mail.composeEmail'),
      data: request,
    });
    if (sent) {
      this.text.set('');
      this.attachments.set([]);
      this.mentions.clear();
      this.posted.emit();
    }
  }

  protected userAvatar(userId: number): string {
    return this.contentUrls.image('res.users', userId, 'image_128', 128);
  }

  protected partnerAvatar(partnerId: number): string {
    return this.contentUrls.image(ChatterComposer.partnerModel, partnerId, 'image_128', 128);
  }

  protected fileIcon(mimetype: string | false): IconName {
    return MimetypeIcon.mimetypeIcon(mimetype || '');
  }
}
