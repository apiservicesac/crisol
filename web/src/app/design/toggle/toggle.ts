import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';

/** A 30 by 18 pixel switch: grey when off, the accent when on. */
@Component({
  selector: 'button[crisol-toggle]',
  template: `<span
    class="absolute top-0.5 left-0.5 size-3.5 rounded-full bg-on-accent shadow-[0_1px_2px_rgb(0_0_0/0.2)]
      transition-transform duration-150 ease-out"
    [class.translate-x-3]="checked()"
  ></span>`,
  host: {
    type: 'button',
    role: 'switch',
    class: 'relative h-4.5 w-7.5 shrink-0 rounded-full transition-colors duration-150',
    '[class.bg-accent]': 'checked()',
    '[class.bg-line-strong]': '!checked()',
    '[attr.aria-checked]': 'checked()',
    '[disabled]': 'disabled()',
    '[class.opacity-50]': 'disabled()',
    '[class.cursor-default]': 'disabled()',
    '(click)': 'checked.set(!checked())',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Toggle {
  readonly checked = model(false);
  readonly disabled = input(false);
}
