import { Injectable, inject } from '@angular/core';
import { ApiClient } from './apiClient';
import type { StoredContent } from './types/storedContent';
import type { UploadedAttachment } from './types/uploadedAttachment';

@Injectable({ providedIn: 'root' })
export class ContentApi {
  static readonly attachmentModel = 'ir.attachment';

  private readonly client = inject(ApiClient);

  storeContent(file: File): Promise<StoredContent> {
    const form = new FormData();
    form.append('file', file, file.name);
    return this.client.postForm<StoredContent>('/content', form);
  }

  async uploadAttachments(
    files: readonly File[],
    record: { model: string; id: number } | null,
  ): Promise<UploadedAttachment[]> {
    const form = new FormData();
    if (record) {
      form.append('res_model', record.model);
      form.append('res_id', String(record.id));
    }
    for (const file of files) {
      form.append('file', file, file.name);
    }
    const result = await this.client.postForm<{ attachments: UploadedAttachment[] }>('/attachments', form);
    return result.attachments;
  }
}
