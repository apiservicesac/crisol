import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Tab as AriaTab } from '@angular/aria/tabs';

/** A tab of an `ngTabs` / `ngTabList` set (@angular/aria handles roles, selection and arrow keys). */
@Component({
  selector: 'crisol-tab',
  template: `<ng-content />`,
  hostDirectives: [{ directive: AriaTab, inputs: ['value', 'disabled'] }],
  host: {
    class:
      'cursor-pointer px-3.5 py-2.25 font-medium whitespace-nowrap text-muted outline-none hover:text-ink ' +
      'aria-selected:text-ink aria-selected:shadow-[inset_0_-2px_var(--color-accent)] focus-visible:bg-sunken focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-inset',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Tab {}
