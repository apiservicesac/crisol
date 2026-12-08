import { Directive, ElementRef, computed, inject, input } from '@angular/core';

export type InputAppearance = 'boxed' | 'inline' | 'title' | 'bare';

/**
 * Text control look. `inline` is the form field: no box, a line under it on hover and in the accent on focus;
 * `title` is the same in the form title's large type; `boxed` has a hairline box (notes, invitations); `bare` has no
 * line, for a control that draws its own (the many2many tags). A text area grows from three lines. An invalid control
 * (after a failed save) has the danger line.
 */
@Directive({
  selector: 'input[crisolInput], textarea[crisolInput]',
  host: {
    '[class]': 'classes()',
    '[attr.aria-invalid]': 'invalid() || null',
  },
})
export class Input {
  private static readonly appearanceClasses: Record<InputAppearance, string> = {
    boxed: 'h-field rounded-md border px-2.5 py-2 text-base',
    inline: 'h-field border-0 border-b px-px text-base',
    title: 'border-0 border-b px-0 pt-0.5 pb-0.75 text-2xl leading-[1.2] font-normal tracking-[-0.018em]',
    bare: 'h-5.5 border-0 px-px text-base',
  };
  private static readonly validClasses: Record<InputAppearance, string> = {
    boxed: 'border-line focus:border-accent',
    inline: 'border-transparent hover:border-line-strong focus:border-accent',
    title: 'border-transparent hover:border-line-strong focus:border-accent',
    bare: '',
  };

  private static readonly textAreaClasses = 'h-auto! min-h-16 resize-y py-1.5! leading-normal';

  private readonly textArea = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement.tagName === 'TEXTAREA';
  readonly appearance = input<InputAppearance>('boxed');
  readonly invalid = input(false);

  protected readonly classes = computed(() =>
    [
      'w-full min-w-0 bg-transparent text-ink outline-none placeholder:text-placeholder',
      'transition-[border-color,background-color] duration-120 focus:shadow-none focus-visible:shadow-none',
      'disabled:cursor-default disabled:text-muted read-only:border-transparent',
      Input.appearanceClasses[this.appearance()],
      this.invalid() ? 'border-danger! hover:border-danger focus:border-danger' : Input.validClasses[this.appearance()],
      this.textArea ? Input.textAreaClasses : '',
    ].join(' '),
  );
}
