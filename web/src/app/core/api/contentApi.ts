import { Injectable, inject } from '@angular/core';
import { ApiClient } from './apiClient';
import type { StoredContent } from './types/storedContent';
import type { UploadedAttachment } from './types/uploadedAttachment';

/** File uploads: a content for a binary or image field, or attachments of a record. */
@Injectable({ providedIn: 'root' })
export class ContentApi {
  /** The model of the files attached to records. */
  static readonly attachmentModel = 'ir.attachment';

  private readonly client = inject(ApiClient);

  /** Stores the file; the returned checksum is then written on the field with the record. */
  storeContent(file: File): Promise<StoredContent> {
    const form = new FormData();
    form.append('file', file, file.name);
    return this.client.postForm<StoredContent>('/content', form);
  }

  /** Creates one attachment per file, of the record when given. */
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
