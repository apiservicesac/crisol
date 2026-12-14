import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  SecurityContext,
  computed,
  effect,
  inject,
  viewChild,
} from '@angular/core';
import { DomSanitizer } from '@angular/platform-browser';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-html-widget',
  template: `
    @if (readonly()) {
      <div class="html-content leading-normal" [innerHTML]="html()"></div>
    } @else {
      <div
        #editor
        contenteditable="true"
        role="textbox"
        aria-multiline="true"
        class="html-content w-full leading-normal outline-0 empty:before:text-placeholder empty:before:content-[attr(data-placeholder)]"
        [class]="boxed() ? boxedClasses : inlineClasses"
        [id]="inputId()"
        [attr.data-placeholder]="placeholder()"
        [attr.aria-label]="field().string"
        [attr.aria-invalid]="invalid() || null"
        (input)="edited()"
      ></div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HtmlWidget extends FieldWidget {
  protected readonly inlineClasses =
    'min-h-field border-b border-transparent px-px py-1.25 hover:border-line-strong focus:border-accent';
  protected readonly boxedClasses = 'min-h-37.5 rounded-md border border-line px-3 py-2.5 focus:border-accent';

  private readonly sanitizer = inject(DomSanitizer);
  private readonly editor = viewChild<ElementRef<HTMLElement>>('editor');
  protected readonly html = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
  protected readonly boxed = computed(() => this.display() === 'block');

  constructor() {
    super();
    effect(() => {
      const element = this.editor()?.nativeElement;
      const html = this.html();
      const safe = this.sanitizer.sanitize(SecurityContext.HTML, html) ?? '';
      if (element && element.innerHTML !== safe && document.activeElement !== element) {
        element.innerHTML = safe;
      }
    });
  }

  protected edited(): void {
    const element = this.editor()?.nativeElement;
    if (element) {
      this.setValue(element.textContent.trim() ? element.innerHTML : false);
    }
  }
}
