import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

@Component({
  selector: 'crisol-color-dot',
  template: ``,
  host: {
    class: 'inline-block size-3.5 shrink-0 rounded-full align-middle',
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
