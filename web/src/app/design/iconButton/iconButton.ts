import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

export type IconButtonVariant = 'soft' | 'ghost' | 'light' | 'secondary' | 'accent';
export type IconButtonSize = 'sm' | 'compact' | 'md' | 'lg';

/** Square icon-only button; `label` is its accessible name and tooltip. */
@Component({
  selector: 'button[crisol-icon-button], a[crisol-icon-button]',
  imports: [Icon],
  template: `<crisol-icon [name]="icon()" [size]="iconSize()" />`,
  host: {
    '[class]': 'classes()',
    '[attr.aria-label]': 'label()',
    '[attr.title]': 'label()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class IconButton {
  private static readonly variantClasses: Record<IconButtonVariant, string> = {
    soft: 'border-transparent bg-sunken text-ink hover:bg-line active:bg-line-strong',
    ghost: 'border-transparent bg-transparent text-muted hover:bg-sunken hover:text-ink active:bg-line',
    light: 'border-transparent bg-transparent text-ink hover:bg-sunken active:bg-line',
    secondary: 'border-line-strong bg-surface text-ink hover:bg-sunken active:bg-line',
    accent: 'border-transparent bg-transparent text-accent hover:bg-accent-soft active:bg-accent-line',
  };

  private static readonly sizeClasses: Record<IconButtonSize, string> = {
    sm: 'size-6',
    compact: 'size-7',
    md: 'size-control',
    lg: 'size-10',
  };

  readonly icon = input.required<IconName>();
  readonly label = input.required<string>();
  readonly variant = input<IconButtonVariant>('soft');
  readonly size = input<IconButtonSize>('md');
  readonly iconSize = input(18);

  protected readonly classes = computed(
    () =>
      `inline-grid shrink-0 place-items-center rounded-md border transition-colors disabled:cursor-not-allowed ` +
      `disabled:opacity-50 ${IconButton.sizeClasses[this.size()]} ${IconButton.variantClasses[this.variant()]}`,
  );
}
