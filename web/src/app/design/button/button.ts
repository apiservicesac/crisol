import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

export type ButtonVariant = 'primary' | 'outline' | 'secondary' | 'soft' | 'ghost' | 'link' | 'danger';
export type ButtonSize = 'md' | 'lg';

/**
 * A button in one of Odoo's looks, a step darker while pressed. `outline` is Odoo's `btn-outline-primary` (a form's
 * New); `link` reads as a link (Odoo's `btn-link`);
 * `loading` shows a spinner in place of the icon and keeps the button from being pressed again.
 */
@Component({
  selector: 'button[crisol-button], a[crisol-button]',
  imports: [Icon],
  template: `@if (loading()) {
      <crisol-icon class="animate-spin" name="loading" [size]="16" />
    } @else if (icon(); as name) {
      <crisol-icon [name]="name" [size]="16" />
    }
    <ng-content />`,
  host: {
    '[class]': 'classes()',
    '[attr.aria-busy]': 'loading() || null',
    '[class.pointer-events-none]': 'loading()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Button {
  private static readonly baseClasses =
    'inline-flex items-center justify-center gap-1.5 rounded-md border px-2.5 whitespace-nowrap ' +
    'transition-colors disabled:cursor-not-allowed disabled:opacity-50 aria-disabled:cursor-not-allowed aria-disabled:opacity-50';

  private static readonly variantClasses: Record<ButtonVariant, string> = {
    primary:
      'border-accent bg-accent text-on-accent hover:border-accent-hover hover:bg-accent-hover active:border-accent-pressed active:bg-accent-pressed',
    outline:
      'border-accent bg-transparent text-accent hover:bg-accent hover:text-on-accent active:border-accent-pressed active:bg-accent-pressed active:text-on-accent',
    secondary: 'border-line-strong bg-surface text-ink hover:bg-sunken active:bg-line',
    soft: 'border-transparent bg-sunken text-ink hover:bg-line active:bg-line-strong',
    ghost: 'border-transparent bg-transparent text-muted hover:bg-sunken hover:text-ink active:bg-line',
    link: 'border-transparent bg-transparent px-1 text-accent hover:text-accent-hover hover:underline active:text-accent-pressed',
    danger: 'border-danger bg-danger text-on-accent hover:opacity-90 active:opacity-80',
  };

  private static readonly sizeClasses: Record<ButtonSize, string> = {
    md: 'h-control text-base',
    lg: 'h-11 text-base',
  };

  readonly variant = input<ButtonVariant>('secondary');
  readonly size = input<ButtonSize>('md');
  readonly icon = input<IconName>();
  readonly loading = input(false);

  protected readonly classes = computed(
    () => `${Button.baseClasses} ${Button.variantClasses[this.variant()]} ${Button.sizeClasses[this.size()]}`,
  );
}
