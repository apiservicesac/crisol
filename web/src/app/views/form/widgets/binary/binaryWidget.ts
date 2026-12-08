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
  templateUrl: './binaryWidget.html',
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
