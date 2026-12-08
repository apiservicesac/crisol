import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Tab as AriaTab } from '@angular/aria/tabs';

export type TabAppearance = 'underline' | 'boxed';

/**
 * A tab of an `ngTabs` / `ngTabList` set (@angular/aria handles roles, selection and arrow keys). `underline` marks
 * the selected tab with the accent line (settings, dialogs); `boxed` is the form notebook's, as Odoo's: the selected
 * tab is a box joined to its page.
 */
@Component({
  selector: 'crisol-tab',
  template: `<ng-content />`,
  hostDirectives: [{ directive: AriaTab, inputs: ['value', 'disabled'] }],
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Tab {
  private static readonly appearanceClasses: Record<TabAppearance, string> = {
    underline: 'px-3.5 py-2.25 aria-selected:shadow-[inset_0_-2px_var(--color-accent)]',
    boxed:
      'rounded-t-md border border-transparent px-4 py-2 hover:border-line hover:border-b-transparent ' +
      'aria-selected:border-line aria-selected:border-b-transparent aria-selected:bg-surface',
  };

  readonly appearance = input<TabAppearance>('underline');

  protected readonly classes = computed(
    () =>
      'cursor-pointer font-medium whitespace-nowrap text-muted outline-none hover:text-ink aria-selected:text-ink ' +
      'focus-visible:bg-sunken focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-inset ' +
      Tab.appearanceClasses[this.appearance()],
  );
}
