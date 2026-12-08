import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../../../../core/api/contentUrls';
import { Icon } from '../../../../design/icon/icon';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { ContentUpload } from './contentUpload';
import { FieldWidget } from '../fieldWidget';

/**
 * An image field, as Odoo's `widget="image"`: the picture (its 256 px copy), with upload, replace and clear. A new
 * image shows from the picked file until the record is saved; the avatar class floats it to the top right.
 */
@Component({
  selector: 'crisol-image-widget',
  imports: [Icon, IconButton, Skeleton, TranslocoPipe],
  providers: [ContentUpload],
  templateUrl: './imageWidget.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ImageWidget extends FieldWidget {
  protected readonly upload = inject(ContentUpload);
  private readonly contentUrls = inject(ContentUrls);
  private readonly localPreview = signal<{ checksum: string; url: string } | null>(null);

  protected readonly hasImage = computed(() => typeof this.value() === 'string');
  /** The picked file, the saved image, or the server's initial avatar of a saved record without one. */
  protected readonly previewUrl = computed(() => {
    const value = this.value();
    const local = this.localPreview();
    if (typeof value === 'string' && local?.checksum === value) {
      return local.url;
    }
    const recordId = this.form.recordId();
    if (recordId === null || this.changed()) {
      return null;
    }
    const unique = typeof value === 'string' ? value : undefined;
    return this.contentUrls.image(this.form.model(), recordId, this.fieldName(), 256, unique);
  });

  constructor() {
    super();
    inject(DestroyRef).onDestroy(() => {
      this.releasePreview();
    });
  }

  protected async pick(event: Event): Promise<void> {
    const file = ContentUpload.pickedFile(event);
    const stored = file ? await this.upload.store(file) : null;
    if (file && stored) {
      this.releasePreview();
      this.localPreview.set({ checksum: stored.checksum, url: URL.createObjectURL(file) });
      this.setValue(stored.checksum);
    }
  }

  protected clear(): void {
    this.setValue(false);
  }

  private releasePreview(): void {
    const local = this.localPreview();
    if (local) {
      URL.revokeObjectURL(local.url);
      this.localPreview.set(null);
    }
  }
}
