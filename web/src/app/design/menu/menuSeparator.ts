import { ChangeDetectionStrategy, Component } from '@angular/core';

/** A hairline across the menu between its sections. */
@Component({
  selector: 'crisol-menu-separator',
  template: '',
  host: { class: 'my-1.5 block h-px bg-line', role: 'separator' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuSeparator {}
