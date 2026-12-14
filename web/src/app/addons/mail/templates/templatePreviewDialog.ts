import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../core/api/recordApi';
import type { NameSearchResult } from '../../../core/api/types/nameSearchResult';
import { Button } from '../../../design/button/button';
import { Dialog } from '../../../design/dialog/dialog';
import { Icon } from '../../../design/icon/icon';
import { Input } from '../../../design/input/input';
import { MailApi } from '../api/mailApi';
import type { TemplatePreview } from '../api/templatePreview';

export interface TemplatePreviewRequest {
  template_id?: number;
}

@Component({
  selector: 'crisol-template-preview-dialog',
  imports: [Button, Dialog, Icon, Input, TranslocoPipe],
  templateUrl: './templatePreviewDialog.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TemplatePreviewDialog {
  static readonly languageModel = 'res.lang';

  private readonly mailApi = inject(MailApi);
  private readonly recordApi = inject(RecordApi);
  protected readonly dialogRef = inject<DialogRef<void>>(DialogRef);
  private readonly templateId = inject<TemplatePreviewRequest>(DIALOG_DATA).template_id ?? 0;

  protected readonly query = signal('');
  protected readonly chosen = signal<NameSearchResult | null>(null);
  protected readonly language = signal('');

  private readonly template = injectQuery(() => ({
    ...this.recordApi.readQuery(MailApi.templateModel, [this.templateId], ['model', 'name']),
  }));
  protected readonly model = computed(() => {
    const model = this.template.data()?.[0]?.['model'];
    return typeof model === 'string' ? model : '';
  });
  protected readonly matches = injectQuery(() => ({
    ...this.recordApi.nameSearchQuery(this.model(), this.query(), this.query() === '' ? 1 : 8),
    enabled: this.model() !== '',
  }));
  protected readonly record = computed(
    () => this.chosen() ?? (this.query() === '' ? (this.matches.data()?.[0] ?? null) : null),
  );
  protected readonly languages = injectQuery(() => ({
    ...this.recordApi.searchReadQuery(TemplatePreviewDialog.languageModel, {
      domain: [['active', '=', true]],
      fields: ['code', 'name'],
      limit: 80,
      offset: 0,
    }),
  }));
  protected readonly preview = injectQuery(() => {
    const record = this.record();
    return {
      queryKey: ['mail', 'templatePreview', this.templateId, record?.[0] ?? 0, this.language()],
      queryFn: () => this.mailApi.previewTemplate(this.templateId, record?.[0] ?? 0, this.language()),
      enabled: record !== null,
      retry: false,
    };
  });

  protected choose(record: NameSearchResult): void {
    this.chosen.set(record);
    this.query.set('');
  }

  protected search(text: string): void {
    this.chosen.set(null);
    this.query.set(text);
  }

  protected recipients(email: TemplatePreview): string {
    return [email.email_to, ...email.partners].filter((recipient) => recipient !== '').join(', ') || '—';
  }

  protected languageCode(record: Record<string, unknown>): string {
    const code = record['code'];
    return typeof code === 'string' ? code : '';
  }

  protected languageName(record: Record<string, unknown>): string {
    const name = record['name'];
    return typeof name === 'string' ? name : '';
  }
}
