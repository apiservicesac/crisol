import { Directive, computed, input } from '@angular/core';

export type InputAppearance = 'boxed' | 'inline' | 'title';

/**
 * Text control look. `boxed` is the toolbar/dialog input; `inline` is the form field as Odoo draws it: no box, a line
 * under it on hover and focus, plain text when read-only; `title` is the same in the title's large type.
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
    boxed:
      'h-8 rounded-md border border-line-strong px-2.5 text-base focus:border-accent focus:ring-3 focus:ring-accent-soft',
    inline: 'h-8 border-0 border-b border-transparent px-0.5 text-base hover:border-line-strong focus:border-accent',
    title:
      'border-0 border-b border-transparent px-0 py-0.5 text-4xl font-semibold tracking-tight hover:border-line-strong focus:border-accent',
  };

  readonly appearance = input<InputAppearance>('boxed');
  readonly invalid = input(false);
  readonly dirty = input(false);

  protected readonly classes = computed(() =>
    [
      'w-full min-w-0 text-ink outline-none transition-[border-color,box-shadow] placeholder:text-subtle',
      'disabled:cursor-not-allowed disabled:text-muted',
      'read-only:border-transparent read-only:bg-transparent read-only:focus:ring-0',
      Input.appearanceClasses[this.appearance()],
      this.dirty() ? 'bg-dirty' : this.appearance() === 'boxed' ? 'bg-surface' : 'bg-transparent',
      this.invalid() ? 'border-danger hover:border-danger' : '',
    ].join(' '),
  );
}
