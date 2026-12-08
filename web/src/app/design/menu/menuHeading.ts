import { ChangeDetectionStrategy, Component } from '@angular/core';

/** The heading of a menu's section, small and grey. */
@Component({
  selector: 'crisol-menu-heading',
  template: `<ng-content />`,
  host: { class: 'block px-4 pt-2 pb-1 text-xs font-medium text-subtle', role: 'presentation' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuHeading {}
