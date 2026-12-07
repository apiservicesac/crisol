import { Injectable, inject, signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ContentApi } from '../../../../core/api/contentApi';
import { ErrorDescriber } from '../../../../core/api/errorDescriber';
import type { StoredContent } from '../../../../core/api/types/storedContent';
import { ToastStore } from '../../../../core/feedback/toastStore';

/**
 * The upload of one file for a binary or image widget: stores it on the server (the field then takes its checksum
 * and is saved with the record) and reports failures as toasts. Provided per widget.
 */
@Injectable()
export class ContentUpload {
  private readonly contentApi = inject(ContentApi);
  private readonly errorDescriber = inject(ErrorDescriber);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);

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
      this.toastStore.show('danger', this.errorDescriber.describe(error) || this.transloco.translate('errors.unknown'));
      return null;
    } finally {
      this.busy.set(false);
    }
  }
}
