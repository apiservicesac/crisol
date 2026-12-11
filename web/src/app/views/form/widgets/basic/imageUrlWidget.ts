import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-image-url-widget',
  template: `
    @if (source(); as url) {
      <img class="mx-auto block size-50 rounded-sm bg-surface p-2" [src]="url" alt="" />
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ImageUrlWidget extends FieldWidget {
  private static readonly allowedSource = /^(data:image\/(png|jpeg|gif|webp|svg\+xml)[;,]|https?:\/\/)/i;

  protected readonly source = computed(() => {
    const value = this.value();
    return typeof value === 'string' && ImageUrlWidget.allowedSource.test(value) ? value : null;
  });
}
