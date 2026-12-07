import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../../../../core/api/contentUrls';
import { Icon } from '../../../../design/icon/icon';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { ContentUpload } from './contentUpload';
import { FieldWidget } from '../fieldWidget';

/**
 * A binary field, as Odoo's `widget="binary"`: the file name (from the field named by `filename`), download once
 * saved, upload and clear. Uploading also fills the file name field.
 */
@Component({
  selector: 'crisol-binary-widget',
  imports: [Icon, IconButton, TranslocoPipe],
  providers: [ContentUpload],
  template: `
    <div class="flex min-h-7.5 items-center gap-1.5" [id]="inputId()">
      @if (hasFile()) {
        <crisol-icon name="file" [size]="16" class="text-muted" />
        <span class="min-w-0 truncate" [class.text-accent]="changed()">{{ fileName() }}</span>
        @if (downloadUrl(); as url) {
          <a
            crisol-icon-button
            icon="download"
            size="sm"
            variant="ghost"
            [iconSize]="14"
            [href]="url"
            [label]="'files.download' | transloco"
          ></a>
        } @else {
          <span class="text-sm text-subtle">{{ 'files.unsavedFile' | transloco }}</span>
        }
      } @else {
        <span class="text-subtle">{{ (upload.busy() ? 'files.uploading' : 'files.noFile') | transloco }}</span>
      }
      @if (!readonly()) {
        <button
          crisol-icon-button
          type="button"
          size="sm"
          variant="ghost"
          icon="upload"
          [iconSize]="14"
          [label]="(hasFile() ? 'files.replace' : 'files.uploadFile') | transloco"
          [disabled]="upload.busy()"
          (click)="picker.click()"
        ></button>
        @if (hasFile()) {
          <button
            crisol-icon-button
            type="button"
            size="sm"
            variant="ghost"
            icon="trash"
            [iconSize]="14"
            [label]="'files.clear' | transloco"
            [disabled]="upload.busy()"
            (click)="clear()"
          ></button>
        }
      }
      <input #picker type="file" class="hidden" (change)="pick($event)" />
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BinaryWidget extends FieldWidget {
  protected readonly upload = inject(ContentUpload);
  private readonly contentUrls = inject(ContentUrls);

  private readonly filenameField = computed(() => this.node().attrs['filename'] ?? null);
  protected readonly hasFile = computed(() => typeof this.value() === 'string');
  protected readonly fileName = computed(() => {
    const fieldName = this.filenameField();
    const name = fieldName ? this.form.state.values()[fieldName] : null;
    return typeof name === 'string' && name !== '' ? name : this.field().string;
  });
  protected readonly downloadUrl = computed(() => {
    const recordId = this.form.recordId();
    if (recordId === null || this.changed()) {
      return null;
    }
    return this.contentUrls.fieldContent(this.form.model(), recordId, this.fieldName(), {
      download: true,
      ...(this.filenameField() ? { filenameField: this.filenameField() ?? '' } : {}),
    });
  });

  protected async pick(event: Event): Promise<void> {
    const file = ContentUpload.pickedFile(event);
    const stored = file ? await this.upload.store(file) : null;
    if (!stored) {
      return;
    }
    this.setValue(stored.checksum);
    const fieldName = this.filenameField();
    if (fieldName) {
      this.form.state.setValue(fieldName, stored.name);
    }
  }

  protected clear(): void {
    this.setValue(false);
    const fieldName = this.filenameField();
    if (fieldName) {
      this.form.state.setValue(fieldName, false);
    }
  }
}
