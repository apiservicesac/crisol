import { Injectable } from '@angular/core';
import type { ServerRecord } from './types/recordValues';

export type ImageSize = 128 | 256 | 512 | 1024 | 1920;

@Injectable({ providedIn: 'root' })
export class ContentUrls {
  image(model: string, recordId: number, fieldName: string, size?: ImageSize, unique?: string): string {
    const path = ['/api/v1/image', model, String(recordId), fieldName, ...(size ? [String(size)] : [])].join('/');
    return this.withQuery(path, { unique });
  }

  recordImage(model: string, record: ServerRecord, imageField: string | null): string | null {
    const value = imageField ? record[imageField] : false;
    if (!imageField || value === false) {
      return null;
    }
    return this.image(model, record.id, imageField, 128, typeof value === 'string' ? value : undefined);
  }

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
