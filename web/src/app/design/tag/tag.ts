import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { Icon } from '../icon/icon';

/**
 * A tag chip in one of Odoo's twelve tag colors (`tokens.css`, 0 is grey): a pale tint of the color with a darker
 * text and a hairline of it. With `removeLabel` it ends in a small × that emits `removed`.
 */
@Component({
  selector: 'crisol-tag',
  imports: [Icon],
  template: `<span class="truncate"><ng-content /></span>
    @if (removeLabel(); as label) {
      <button
        type="button"
        class="-mr-0.75 grid size-3.5 shrink-0 place-items-center rounded-full p-0 opacity-70 hover:bg-[color-mix(in_srgb,var(--tag-color)_25%,transparent)] hover:opacity-100"
        [attr.aria-label]="label"
        (click)="removed.emit()"
      >
        <crisol-icon name="close" [size]="10" [strokeWidth]="2.2" />
      </button>
    }`,
  host: {
    class:
      'inline-flex h-5 max-w-full shrink-0 items-center gap-1 rounded-full px-2 text-xs font-medium whitespace-nowrap ' +
      'bg-[color-mix(in_srgb,var(--tag-color)_16%,var(--color-surface))] ' +
      'text-[color-mix(in_srgb,var(--tag-color)_62%,var(--color-ink))] ' +
      'shadow-[inset_0_0_0_1px_color-mix(in_srgb,var(--tag-color)_22%,transparent)] ' +
      'dark:text-[color-mix(in_srgb,var(--tag-color)_50%,var(--color-on-accent))] ' +
      'dark:shadow-[inset_0_0_0_1px_color-mix(in_srgb,var(--tag-color)_28%,transparent)]',
    '[style.--tag-color]': 'colorToken()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Tag {
  static readonly colorCount = 12;

  readonly color = input(0);
  /** The accessible name of the remove button; without it the tag cannot be removed. */
  readonly removeLabel = input<string | null>(null);
  readonly removed = output();

  protected readonly colorToken = computed(() => {
    const index = Math.trunc(this.color());
    return `var(--color-tag-${index > 0 && index < Tag.colorCount ? index : 0})`;
  });
}
