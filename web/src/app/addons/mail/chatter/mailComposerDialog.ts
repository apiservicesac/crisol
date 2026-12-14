import { DialogRef, DIALOG_DATA } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ContentApi } from '../../../core/api/contentApi';
import { RecordApi } from '../../../core/api/recordApi';
import type { NameSearchResult } from '../../../core/api/types/nameSearchResult';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { ToastStore } from '../../../core/feedback/toastStore';
import { Button } from '../../../design/button/button';
import { Dialog } from '../../../design/dialog/dialog';
import { Icon } from '../../../design/icon/icon';
import { IconButton } from '../../../design/iconButton/iconButton';
import type { IconName } from '../../../design/icon/iconSet';
import { MimetypeIcon } from '../../../design/icon/mimetypeIcon';
import { DateInput } from '../../../design/datePicker/dateInput';
import { Input } from '../../../design/input/input';
import type { ComposerAttachment } from '../api/composition';
import { MailApi } from '../api/mailApi';
import { MessageBody } from './messageBody';

export interface MailComposerRequest {
  model: string;
  recordId: number;
  text: string;
  attachments: ComposerAttachment[];
  recipients: NameSearchResult[];
}

@Component({
  selector: 'crisol-mail-composer-dialog',
  imports: [Button, DateInput, Dialog, Icon, IconButton, Input, TranslocoPipe],
  templateUrl: './mailComposerDialog.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MailComposerDialog {
  static readonly partnerModel = 'res.partner';

  private readonly mailApi = inject(MailApi);
  private readonly recordApi = inject(RecordApi);
  private readonly contentApi = inject(ContentApi);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  protected readonly dialogRef = inject<DialogRef<boolean>>(DialogRef);
  protected readonly request = inject<MailComposerRequest>(DIALOG_DATA);

  protected readonly recipients = signal<NameSearchResult[]>(this.request.recipients);
  protected readonly query = signal('');
  protected readonly subject = signal('');
  protected readonly emailCc = signal('');
  protected readonly copying = signal(false);
  protected readonly scheduling = signal(false);
  protected readonly scheduledDate = signal<Date | null>(null);
  protected readonly text = signal(this.request.text);
  protected readonly attachments = signal<ComposerAttachment[]>(this.request.attachments);
  protected readonly templateId = signal<number | null>(null);
  protected readonly uploading = signal(false);
  protected readonly busy = signal(false);

  protected readonly results = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(MailComposerDialog.partnerModel, this.query()),
    enabled: this.query() !== '',
  }));
  protected readonly templates = injectQuery(() => this.mailApi.templatesQuery(this.request.model));
  protected readonly canSend = computed(() => this.text().trim() !== '' || this.attachments().length > 0);

  protected addRecipient(partner: NameSearchResult): void {
    if (!this.recipients().some(([id]) => id === partner[0])) {
      this.recipients.update((recipients) => [...recipients, partner]);
    }
    this.query.set('');
  }

  protected removeRecipient(partnerId: number): void {
    this.recipients.update((recipients) => recipients.filter(([id]) => id !== partnerId));
  }

  protected async chooseTemplate(value: string): Promise<void> {
    const templateId = value === '' ? null : Number(value);
    this.templateId.set(templateId);
    if (templateId === null) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      const rendered = await this.mailApi.renderTemplate(templateId, this.request.recordId);
      this.subject.set(rendered.subject);
      this.text.set(MessageBody.editableText(rendered.body));
      const attached = new Set(this.attachments().map((attachment) => attachment.id));
      const added = rendered.attachments.filter((attachment) => !attached.has(attachment.id));
      this.attachments.update((current) => [...current, ...added]);
      const known = new Set(this.recipients().map(([id]) => id));
      const missing = rendered.partners.filter(([id]) => !known.has(id));
      this.recipients.update((recipients) => [...recipients, ...missing]);
    }, this.busy);
  }

  protected async attach(picker: HTMLInputElement): Promise<void> {
    const files = [...(picker.files ?? [])];
    picker.value = '';
    if (files.length === 0) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      const uploaded = await this.contentApi.uploadAttachments(files, {
        model: this.request.model,
        id: this.request.recordId,
      });
      this.attachments.update((current) => [...current, ...uploaded]);
    }, this.uploading);
  }

  protected removeAttachment(attachmentId: number): void {
    this.attachments.update((current) => current.filter((attachment) => attachment.id !== attachmentId));
  }

  protected async send(): Promise<void> {
    if (!this.canSend()) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      await this.mailApi.sendComposition(this.composition());
      this.dialogRef.close(true);
    }, this.busy);
  }

  protected async saveAsTemplate(): Promise<void> {
    await this.errorReporter.attempt(async () => {
      const templateId = await this.mailApi.saveCompositionAsTemplate(this.composition());
      this.templateId.set(templateId);
      this.toastStore.show('success', this.transloco.translate('mail.templateSaved'));
    }, this.busy);
  }

  protected fileIcon(mimetype: string | false): IconName {
    return MimetypeIcon.mimetypeIcon(mimetype || '');
  }

  private composition() {
    return {
      model: this.request.model,
      recordId: this.request.recordId,
      subject: this.subject(),
      body: MessageBody.composeMessageBody(this.text()),
      partnerIds: this.recipients().map(([id]) => id),
      attachmentIds: this.attachments().map((attachment) => attachment.id),
      templateId: this.templateId(),
      emailCc: this.copying() ? this.emailCc() : '',
      scheduledDate: this.scheduling() ? this.scheduledDate() : null,
    };
  }
}
