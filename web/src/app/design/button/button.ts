import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

export type ButtonVariant = 'primary' | 'secondary' | 'soft' | 'ghost' | 'danger';
export type ButtonSize = 'md' | 'lg';

@Component({
  selector: 'button[crisol-button], a[crisol-button]',
  imports: [Icon],
  template: `@if (icon(); as name) {
      <crisol-icon [name]="name" [size]="16" />
    }
    <ng-content />`,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Button {
  private static readonly baseClasses =
    'inline-flex items-center justify-center gap-1.5 rounded-sm border px-3 font-medium whitespace-nowrap ' +
    'transition-colors disabled:cursor-not-allowed disabled:opacity-50 aria-disabled:cursor-not-allowed aria-disabled:opacity-50';

  private static readonly variantClasses: Record<ButtonVariant, string> = {
    primary: 'border-accent bg-accent text-on-accent hover:border-accent-hover hover:bg-accent-hover',
    secondary: 'border-line-strong bg-surface text-ink hover:bg-sunken',
    soft: 'border-transparent bg-sunken text-ink hover:bg-line',
    ghost: 'border-transparent bg-transparent text-muted hover:bg-sunken hover:text-ink',
    danger: 'border-danger bg-danger text-on-accent hover:opacity-90',
  };

  private static readonly sizeClasses: Record<ButtonSize, string> = {
    md: 'h-control text-base',
    lg: 'h-11 text-base',
  };

  readonly variant = input<ButtonVariant>('secondary');
  readonly size = input<ButtonSize>('md');
  readonly icon = input<IconName>();

  protected readonly classes = computed(
    () => `${Button.baseClasses} ${Button.variantClasses[this.variant()]} ${Button.sizeClasses[this.size()]}`,
  );
}
