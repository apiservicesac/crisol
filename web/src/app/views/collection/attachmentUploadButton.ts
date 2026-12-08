import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ContentApi } from '../../core/api/contentApi';
import { RecordMutations } from '../../core/data/recordMutations';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ToastStore } from '../../core/feedback/toastStore';
import { PluralKey } from '../../core/i18n/pluralKey';
import { Button } from '../../design/button/button';

/** Upload of the attachments list: the files picked become attachments, of the record it was opened from if any. */
@Component({
  selector: 'crisol-attachment-upload-button',
  imports: [Button, TranslocoPipe],
  template: `
    <button crisol-button type="button" icon="upload" [disabled]="uploading()" (click)="picker.click()">
      {{ (uploading() ? 'files.uploading' : 'files.upload') | transloco }}
    </button>
    <input #picker type="file" multiple class="hidden" (change)="upload($event)" />
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AttachmentUploadButton {
  private readonly contentApi = inject(ContentApi);
  private readonly mutations = inject(RecordMutations);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  readonly model = input.required<string>();
  readonly activeRecord = input<{ model: string; id: number } | null>(null);
  protected readonly uploading = signal(false);

  protected async upload(event: Event): Promise<void> {
    const picker = event.target instanceof HTMLInputElement ? event.target : null;
    const files = picker?.files ? [...picker.files] : [];
    if (picker) {
      picker.value = '';
    }
    if (files.length === 0) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      const created = await this.contentApi.uploadAttachments(files, this.activeRecord());
      await this.mutations.refresh(this.model());
      this.toastStore.show(
        'success',
        this.transloco.translate(PluralKey.pluralKey('files.uploaded', created.length), { count: created.length }),
      );
    }, this.uploading);
  }
}
