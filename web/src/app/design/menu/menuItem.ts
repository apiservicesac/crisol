import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { MenuItem as AriaMenuItem } from '@angular/aria/menu';

/** A row of a menu: full width, 32 pixels high, tinted under the pointer; `indented` under a section heading. */
@Component({
  selector: 'crisol-menu-item',
  template: `<ng-content />`,
  hostDirectives: [{ directive: AriaMenuItem, inputs: ['value', 'disabled'] }],
  host: {
    class:
      'flex min-h-8 w-full cursor-pointer items-center gap-2.5 py-1.25 pr-4 text-left whitespace-nowrap text-ink ' +
      'outline-none transition-colors duration-100 hover:bg-hover data-[active=true]:bg-hover ' +
      'aria-disabled:cursor-default aria-disabled:text-subtle aria-disabled:hover:bg-transparent',
    '[class.pl-7]': 'indented()',
    '[class.pl-4]': '!indented()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuItem {
  readonly item = inject<AriaMenuItem<string>>(AriaMenuItem);
  readonly indented = input(false);
}
