import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../../../../core/api/contentUrls';
import { Button } from '../../../../design/button/button';
import { Icon } from '../../../../design/icon/icon';
import { FieldWidget } from '../fieldWidget';

/**
 * `widget="attachment_preview"` on an `ir.attachment` form: the image itself when it is one, otherwise its type,
 * with download and open links. The field holds the checksum; the content comes from the attachment endpoint.
 */
@Component({
  selector: 'crisol-attachment-preview-widget',
  imports: [Button, Icon, TranslocoPipe],
  template: `
    @if (attachmentId(); as id) {
      <div class="mb-4 flex flex-wrap items-end gap-4">
        @if (isImage()) {
          <img
            class="max-h-60 max-w-full rounded-md border border-line bg-sunken object-contain"
            [src]="contentUrl(id)"
            [alt]="'files.preview' | transloco"
          />
        } @else {
          <span class="grid size-24 place-items-center rounded-lg border border-line bg-sunken text-muted">
            <crisol-icon name="file" [size]="32" />
          </span>
        }
        <span class="flex gap-2">
          <a crisol-button icon="download" [href]="downloadUrl(id)">{{ 'files.download' | transloco }}</a>
          <a crisol-button variant="light" icon="externalLink" target="_blank" rel="noopener" [href]="contentUrl(id)">
            {{ 'files.open' | transloco }}
          </a>
        </span>
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AttachmentPreviewWidget extends FieldWidget {
  private readonly contentUrls = inject(ContentUrls);
  protected readonly attachmentId = computed(() =>
    typeof this.value() === 'string' && !this.changed() ? this.form.recordId() : null,
  );
  protected readonly isImage = computed(() => {
    const mimetype = this.form.state.values()['mimetype'];
    return typeof mimetype === 'string' && mimetype.startsWith('image/');
  });

  protected contentUrl(id: number): string {
    return `${this.contentUrls.attachment(id)}${this.cacheKey()}`;
  }

  protected downloadUrl(id: number): string {
    return this.contentUrls.attachment(id, true);
  }

  private cacheKey(): string {
    const checksum = this.value();
    return typeof checksum === 'string' ? `?unique=${checksum}` : '';
  }
}
