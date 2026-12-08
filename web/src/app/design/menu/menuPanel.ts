import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { Menu } from '@angular/aria/menu';

export type MenuPanelAlign = 'start' | 'end';

/**
 * A menu's popover: 12 pixel corners, a hairline and the overlay shadow, 4 pixels under its trigger, at least 180
 * pixels wide. Keyboard navigation, typeahead and ARIA roles come from @angular/aria's `ngMenu`. Place it next to
 * its `ngMenuTrigger` inside a `relative` wrapper. `tall` lets a long menu reach the bottom of the screen.
 */
@Component({
  selector: 'crisol-menu-panel',
  template: `<ng-content />`,
  hostDirectives: [{ directive: Menu, outputs: ['itemSelected'] }],
  host: {
    '[class]': 'classes()',
    '[class.hidden]': '!menu.visible()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuPanel {
  readonly menu = inject<Menu<string>>(Menu);
  readonly align = input<MenuPanelAlign>('start');
  readonly width = input('min-w-45');
  readonly tall = input(false);

  protected readonly classes = computed(
    () =>
      `absolute top-full z-30 mt-1 block animate-pop-in overflow-y-auto rounded-xl border border-line bg-surface ` +
      `py-1.5 text-base font-normal text-ink shadow-overlay outline-none ${this.width()} ` +
      `${this.tall() ? 'max-h-[calc(100vh-var(--spacing-nav)-16px)]' : 'max-h-[min(70vh,520px)]'} ` +
      (this.align() === 'end' ? 'right-0 origin-top-right' : 'left-0 origin-top-left'),
  );
}
