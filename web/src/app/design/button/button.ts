import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

export type ButtonVariant = 'primary' | 'secondary' | 'outline' | 'light' | 'link' | 'danger';
export type ButtonSize = 'sm' | 'md' | 'lg';

/**
 * A button: `primary` the screen's main action, `secondary` the others, `outline` a form's New, `light` a quiet
 * action in a bar, `link` reads as a link, `danger` confirms a deletion. `pressed` keeps a secondary button lit (a
 * toggled composer). `loading` shows a spinner in place of the icon and keeps the button from being pressed again.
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
    '[attr.aria-pressed]': 'pressed() || null',
    '[class.pointer-events-none]': 'loading()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Button {
  private static readonly baseClasses =
    'inline-flex items-center justify-center gap-1.5 rounded-md border whitespace-nowrap ' +
    'transition-[background-color,border-color,color,box-shadow] duration-120 ease-out ' +
    'disabled:cursor-default disabled:opacity-55 aria-disabled:cursor-default aria-disabled:opacity-55';

  private static readonly variantClasses: Record<ButtonVariant, string> = {
    primary:
      'border-accent bg-accent font-medium text-on-accent hover:border-accent-hover hover:bg-accent-hover ' +
      'active:border-accent-pressed active:bg-accent-pressed',
    secondary:
      'border-line-strong bg-surface font-medium text-ink hover:bg-sunken active:border-accent-line ' +
      'active:bg-accent-soft aria-pressed:border-accent-line aria-pressed:bg-accent-soft',
    outline: 'border-accent bg-transparent font-medium text-accent hover:bg-accent-soft hover:text-accent-hover',
    light: 'border-transparent font-medium text-ink hover:bg-hover',
    link: 'h-auto! border-transparent px-1! font-normal text-accent hover:text-accent-hover',
    danger: 'border-danger bg-danger font-medium text-on-danger hover:brightness-92',
  };

  private static readonly sizeClasses: Record<ButtonSize, string> = {
    sm: 'h-6.5 px-2.5 text-sm',
    md: 'h-control px-3 text-base',
    lg: 'h-9.5 px-3 text-base',
  };

  readonly variant = input<ButtonVariant>('secondary');
  readonly size = input<ButtonSize>('md');
  readonly icon = input<IconName>();
  readonly loading = input(false);
  readonly pressed = input(false);

  protected readonly classes = computed(() => {
    const variant = this.variant();
    const size =
      variant === 'light' && this.size() === 'md' ? 'h-control px-2 text-base' : Button.sizeClasses[this.size()];
    return `${Button.baseClasses} ${size} ${Button.variantClasses[variant]}`;
  });
}
