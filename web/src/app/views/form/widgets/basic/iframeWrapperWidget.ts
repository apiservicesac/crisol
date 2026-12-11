import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { DomSanitizer } from '@angular/platform-browser';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-iframe-wrapper-widget',
  template: `
    <div class="h-[700px] w-[496px] overflow-hidden rounded-sm border border-line bg-surface shadow-sm">
      <iframe
        class="h-[1123px] w-[794px] origin-top-left scale-[0.625] border-0"
        sandbox=""
        [attr.title]="field().string"
        [srcdoc]="page()"
      ></iframe>
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class IframeWrapperWidget extends FieldWidget {
  private readonly sanitizer = inject(DomSanitizer);

  // Safe only because of sandbox="": never add allow-scripts or allow-same-origin.
  protected readonly page = computed(() => {
    const value = this.value();
    return this.sanitizer.bypassSecurityTrustHtml(typeof value === 'string' ? value : '');
  });
}
