import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

export type IconButtonVariant = 'light' | 'muted' | 'accent';
export type IconButtonSize = 'xs' | 'sm' | 'md';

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
    light: 'text-ink hover:bg-hover',
    muted: 'text-muted hover:bg-hover hover:text-ink',
    accent: 'text-accent hover:bg-hover',
  };

  private static readonly sizeClasses: Record<IconButtonSize, string> = {
    xs: 'size-5.5 rounded-sm',
    sm: 'size-7 rounded-md',
    md: 'size-control rounded-md',
  };

  readonly icon = input.required<IconName>();
  readonly label = input.required<string>();
  readonly variant = input<IconButtonVariant>('light');
  readonly size = input<IconButtonSize>('md');
  readonly iconSize = input(16);

  protected readonly classes = computed(
    () =>
      `inline-grid shrink-0 place-items-center border-0 bg-transparent transition-colors duration-120 ` +
      `disabled:cursor-default disabled:opacity-40 ${IconButton.sizeClasses[this.size()]} ` +
      IconButton.variantClasses[this.variant()],
  );
}
