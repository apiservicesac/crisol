import { Directive, computed, input } from '@angular/core';

export type InputAppearance = 'boxed' | 'inline' | 'title' | 'bare';

/**
 * Text control look. `boxed` is the toolbar/dialog input; `inline` is the form field as Odoo draws it: no box, a line
 * under it on hover and focus, plain text when read-only; `title` is the same in the title's large type; `bare` has
 * no line, for a control that draws its own (the many2many tags). A boxed
 * input keeps its box when read-only and dashes it when disabled, so neither reads as plain text. An invalid
 * control (after a failed save) has the danger line on a pink background, as Odoo's, instead of its normal border.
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
    boxed: 'h-control rounded-md border px-2.5 text-base focus:ring-3',
    inline: 'h-control border-0 border-b px-0.5 text-base',
    title: 'border-0 border-b px-0 py-0.5 text-2xl font-semibold tracking-tight',
    bare: 'h-control border-0 px-0.5 text-base',
  };
  private static readonly validClasses: Record<InputAppearance, string> = {
    boxed: 'border-line-strong focus:border-accent focus:ring-accent-soft',
    inline: 'border-transparent hover:border-line-strong focus:border-accent',
    title: 'border-transparent hover:border-line-strong focus:border-accent',
    bare: '',
  };
  private static readonly invalidClasses = 'border-danger focus:ring-danger-soft';

  readonly appearance = input<InputAppearance>('boxed');
  readonly invalid = input(false);

  private readonly background = computed(() => {
    if (this.invalid()) {
      return 'bg-danger-soft';
    }
    return this.appearance() === 'boxed' ? 'bg-surface' : 'bg-transparent';
  });

  protected readonly classes = computed(() =>
    [
      'w-full min-w-0 text-ink outline-none transition-[border-color,box-shadow] placeholder:text-subtle',
      'disabled:cursor-not-allowed disabled:text-muted',
      this.appearance() === 'boxed'
        ? 'disabled:border-dashed disabled:bg-sunken read-only:focus:ring-0'
        : 'read-only:border-transparent read-only:bg-transparent read-only:focus:ring-0',
      Input.appearanceClasses[this.appearance()],
      this.invalid() ? Input.invalidClasses : Input.validClasses[this.appearance()],
      this.background(),
    ].join(' '),
  );
}
