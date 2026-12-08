import { Injectable } from '@angular/core';
import type { ServerRecord } from './types/recordValues';

export type ImageSize = 128 | 256 | 512 | 1024 | 1920;

/** Where the server serves file contents and images (docs/03-api.md, "Files and images"). */
@Injectable({ providedIn: 'root' })
export class ContentUrls {
  /**
   * An image field of a record, an initial avatar when it is empty. `unique` (the field value, a checksum) lets the
   * browser cache it for a year; without it the browser revalidates with the ETag.
   */
  image(model: string, recordId: number, fieldName: string, size?: ImageSize, unique?: string): string {
    const path = ['/api/v1/image', model, String(recordId), fieldName, ...(size ? [String(size)] : [])].join('/');
    return this.withQuery(path, { unique });
  }

  /**
   * The 128 px image of a listed record, cached by the checksum the list read; null without image field or when the
   * record has no image (the avatar then draws its initials without asking the server).
   */
  recordImage(model: string, record: ServerRecord, imageField: string | null): string | null {
    const value = imageField ? record[imageField] : false;
    if (!imageField || value === false) {
      return null;
    }
    return this.image(model, record.id, imageField, 128, typeof value === 'string' ? value : undefined);
  }

  /** The content of a binary field; `filenameField` names the char field holding its file name. */
  fieldContent(
    model: string,
    recordId: number,
    fieldName: string,
    options: { download?: boolean; filenameField?: string } = {},
  ): string {
    const path = ['/api/v1/content', model, String(recordId), fieldName].join('/');
    return this.withQuery(path, {
      download: options.download ? 'true' : undefined,
      filename_field: options.filenameField,
    });
  }

  /** The content of an attachment. */
  attachment(attachmentId: number, download = false): string {
    return this.withQuery(`/api/v1/attachments/${attachmentId}/content`, {
      download: download ? 'true' : undefined,
    });
  }

  private withQuery(path: string, parameters: Record<string, string | undefined>): string {
    const query = new URLSearchParams(
      Object.entries(parameters).filter(
        (entry): entry is [string, string] => entry[1] !== undefined && entry[1] !== '',
      ),
    ).toString();
    return query ? `${path}?${query}` : path;
  }
}
