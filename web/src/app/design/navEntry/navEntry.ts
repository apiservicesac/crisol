import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';

/**
 * An entry of the navbar: a menu, a systray icon or the company. 30 pixels high, tinted under the pointer and more
 * while its menu is open (`active`). With only an `icon` it is a 34 pixel square with an 18 pixel glyph and, when
 * `badge` counts something, a red counter at its top right.
 */
@Component({
  selector: 'button[crisol-nav-entry], a[crisol-nav-entry]',
  imports: [Icon],
  template: `@if (icon(); as name) {
      <crisol-icon [name]="name" [size]="18" />
    }
    <ng-content />
    @if (badge() > 0) {
      <span
        class="absolute top-px right-0 h-3.75 min-w-3.75 rounded-lg bg-badge px-1 text-center text-[10px] leading-3.75
          font-semibold text-on-accent tabular-nums shadow-[0_0_0_2px_var(--color-canvas)]"
        aria-hidden="true"
        >{{ badge() }}</span
      >
    }`,
  host: {
    '[class]': 'classes()',
    '[attr.aria-expanded]': 'expandable() ? active() : null',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NavEntry {
  readonly icon = input<IconName | null>(null);
  readonly badge = input(0);
  readonly active = input(false);
  /** Opens a menu: `aria-expanded` follows `active`. */
  readonly expandable = input(false);
  /** Only the icon: the square systray button. */
  readonly iconOnly = input(false);

  protected readonly classes = computed(
    () =>
      'relative flex h-7.5 items-center gap-1.5 rounded-md border-0 bg-transparent whitespace-nowrap text-ink ' +
      'transition-colors duration-120 ease-out ' +
      (this.iconOnly() ? 'w-8.5 justify-center px-0 ' : 'px-2.25 ') +
      (this.active() ? 'bg-hover-strong' : 'hover:bg-hover'),
  );
}
