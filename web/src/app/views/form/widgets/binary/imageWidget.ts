import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../../../../core/api/contentUrls';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { Avatar } from '../../../../design/avatar/avatar';
import { Icon } from '../../../../design/icon/icon';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { ContentUpload } from './contentUpload';
import { FieldWidget } from '../fieldWidget';

/**
 * An image field, as Odoo's `widget="image"`: the picture (its 256 px copy), with upload, replace and clear. A new
 * image shows from the picked file until the record is saved. Without an image (or when it fails to load) nothing is
 * asked of the server: an avatar (`oe_avatar`) shows the record's initials, any other image a placeholder.
 */
@Component({
  selector: 'crisol-image-widget',
  imports: [Avatar, Icon, Skeleton, TranslocoPipe],
  providers: [ContentUpload],
  templateUrl: './imageWidget.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ImageWidget extends FieldWidget {
  protected readonly upload = inject(ContentUpload);
  private readonly contentUrls = inject(ContentUrls);
  private readonly localPreview = signal<{ checksum: string; url: string } | null>(null);

  protected readonly failedUrl = signal<string | null>(null);
  protected readonly hasImage = computed(() => typeof this.value() === 'string');
  /** The picked file or the saved image; null without one. */
  protected readonly previewUrl = computed(() => {
    const value = this.value();
    const local = this.localPreview();
    if (typeof value !== 'string') {
      return null;
    }
    if (local?.checksum === value) {
      return local.url;
    }
    const recordId = this.form.recordId();
    if (recordId === null || this.changed()) {
      return null;
    }
    const url = this.contentUrls.image(this.form.model(), recordId, this.fieldName(), 256, value);
    return url === this.failedUrl() ? null : url;
  });
  /** The name whose initials an avatar without image shows; null for other images (they show a placeholder). */
  protected readonly initialsName = computed(() => {
    const name = this.form.state.values()['name'];
    return new ArchElementReader(this.node()).hasClass('oe_avatar') && typeof name === 'string' && name !== ''
      ? name
      : null;
  });

  /** A company's avatar without image: the building instead of an initial. */
  protected readonly companyMark = computed(
    () => this.initialsName() !== null && this.form.state.values()['is_company'] === true,
  );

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
