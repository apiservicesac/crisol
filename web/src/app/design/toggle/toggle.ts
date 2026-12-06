import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';

@Component({
  selector: 'button[crisol-toggle]',
  template: `<span
    class="absolute top-0.75 size-3.5 rounded-full bg-surface transition-[left]"
    [class]="checked() ? 'left-4.25' : 'left-0.75'"
  ></span>`,
  host: {
    type: 'button',
    role: 'switch',
    class: 'relative h-5 w-8.5 shrink-0 rounded-full transition-colors',
    '[class.bg-accent]': 'checked()',
    '[class.bg-line-strong]': '!checked()',
    '[attr.aria-checked]': 'checked()',
    '[disabled]': 'disabled()',
    '[class.opacity-50]': 'disabled()',
    '[class.cursor-not-allowed]': 'disabled()',
    '(click)': 'checked.set(!checked())',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Toggle {
  readonly checked = model(false);
  readonly disabled = input(false);
}
