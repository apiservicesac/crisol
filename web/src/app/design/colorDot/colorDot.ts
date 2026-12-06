import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

/** The dot of an Odoo color index (0 to 11, the tag colors of `tokens.css`); 0 is "no color". */
@Component({
  selector: 'crisol-color-dot',
  template: ``,
  host: {
    class: 'inline-block size-4 shrink-0 rounded-full border border-line align-middle',
    '[style.background-color]': 'background()',
    '[attr.title]': 'label()',
    role: 'img',
    '[attr.aria-label]': 'label()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorDot {
  static readonly colorCount = 12;

  readonly color = input.required<number>();
  readonly label = input<string | null>(null);

  protected readonly background = computed(() => {
    const index = Math.trunc(this.color());
    return `var(--color-tag-${index >= 0 && index < ColorDot.colorCount ? index : 0})`;
  });
}
