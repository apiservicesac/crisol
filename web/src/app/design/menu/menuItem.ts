import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { MenuItem as AriaMenuItem } from '@angular/aria/menu';

@Component({
  selector: 'crisol-menu-item',
  template: `<ng-content />`,
  hostDirectives: [{ directive: AriaMenuItem, inputs: ['value', 'disabled'] }],
  host: {
    class:
      'flex cursor-pointer items-center gap-2 rounded-sm px-2.5 py-1.5 text-base text-ink outline-none ' +
      'data-[active=true]:bg-sunken hover:bg-sunken aria-disabled:cursor-not-allowed aria-disabled:text-subtle ' +
      'aria-disabled:hover:bg-transparent',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuItem {
  readonly item = inject<AriaMenuItem<string>>(AriaMenuItem);
}
