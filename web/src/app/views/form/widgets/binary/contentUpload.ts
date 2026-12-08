import { Injectable, inject, signal } from '@angular/core';
import { ContentApi } from '../../../../core/api/contentApi';
import { ErrorReporter } from '../../../../core/feedback/errorReporter';
import type { StoredContent } from '../../../../core/api/types/storedContent';

/**
 * The upload of one file for a binary or image widget: stores it on the server (the field then takes its checksum
 * and is saved with the record) and reports failures as toasts. Provided per widget.
 */
@Injectable()
export class ContentUpload {
  private readonly contentApi = inject(ContentApi);
  private readonly errorReporter = inject(ErrorReporter);

  readonly busy = signal(false);

  /** The file picked in an `<input type="file">`, emptied so the same file can be picked again. */
  static pickedFile(event: Event): File | null {
    if (!(event.target instanceof HTMLInputElement)) {
      return null;
    }
    const file = event.target.files?.item(0) ?? null;
    event.target.value = '';
    return file;
  }

  async store(file: File): Promise<StoredContent | null> {
    this.busy.set(true);
    try {
      return await this.contentApi.storeContent(file);
    } catch (error: unknown) {
      this.errorReporter.report(error);
      return null;
    } finally {
      this.busy.set(false);
    }
  }
}
