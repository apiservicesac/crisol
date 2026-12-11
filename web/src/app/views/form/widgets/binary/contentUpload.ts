import { Injectable, inject, signal } from '@angular/core';
import { ContentApi } from '../../../../core/api/contentApi';
import { ErrorReporter } from '../../../../core/feedback/errorReporter';
import type { StoredContent } from '../../../../core/api/types/storedContent';

@Injectable()
export class ContentUpload {
  private readonly contentApi = inject(ContentApi);
  private readonly errorReporter = inject(ErrorReporter);

  readonly busy = signal(false);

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
