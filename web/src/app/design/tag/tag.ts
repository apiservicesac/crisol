import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

/**
 * A tag chip in one of Odoo's twelve tag colors (`tokens.css`): 0 is "no color", grey; the others tint the chip with
 * their color.
 */
@Component({
  selector: 'crisol-tag',
  template: `<ng-content />`,
  host: {
    class: 'inline-flex h-5.5 max-w-full items-center gap-1 truncate rounded-full px-2 text-xs font-semibold text-ink',
    '[style.background-color]': 'background()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Tag {
  static readonly colorCount = 12;

  readonly color = input(0);

  protected readonly background = computed(() => {
    const index = Math.trunc(this.color());
    return index > 0 && index < Tag.colorCount
      ? `color-mix(in srgb, var(--color-tag-${index}) 30%, var(--color-surface))`
      : 'var(--color-tag-0)';
  });
}
