import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { DomSanitizer } from '@angular/platform-browser';
import { FieldWidget } from '../fieldWidget';

/**
 * Odoo's `iframe_wrapper`: an HTML page the server rendered (the Document Layout wizard's sample document), shown in
 * a sandboxed frame where nothing runs, as a scaled-down A4 sheet.
 */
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

  /**
   * The frame is sandboxed without scripts, so the page keeps its styles. Trusting the HTML is only safe because of
   * `sandbox=""`: never add `allow-scripts` or `allow-same-origin` to it, or the server's HTML could run as the client.
   */
  protected readonly page = computed(() => {
    const value = this.value();
    return this.sanitizer.bypassSecurityTrustHtml(typeof value === 'string' ? value : '');
  });
}
