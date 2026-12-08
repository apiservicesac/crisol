import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { Menu } from '@angular/aria/menu';

export type MenuPanelAlign = 'start' | 'end';

/**
 * Dropdown surface over the `ngMenu` pattern: keyboard navigation, typeahead and ARIA roles come from
 * @angular/aria. Place it next to its `ngMenuTrigger` inside a `relative` wrapper.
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
  readonly width = input('w-60');

  protected readonly classes = computed(
    () =>
      `absolute top-full z-30 mt-1 max-h-[70vh] overflow-y-auto rounded-lg border border-line bg-surface p-2 ` +
      `shadow-overlay outline-none ${this.width()} ${this.align() === 'end' ? 'right-0' : 'left-0'}`,
  );
}
