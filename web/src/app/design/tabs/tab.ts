import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Tab as AriaTab } from '@angular/aria/tabs';

export type TabAppearance = 'underline' | 'boxed';

/**
 * A tab of an `ngTabs` / `ngTabList` set (@angular/aria handles roles, selection and arrow keys). `underline` marks
 * the selected tab with the accent line (settings, dialogs); `boxed` is the form notebook's, as Odoo 20's: every tab
 * a bordered box on the canvas, the selected one on the view color with a 2 px accent top and text, joined to its page.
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
    underline:
      'px-3.5 py-2.25 font-medium text-muted hover:text-ink aria-selected:text-ink ' +
      'aria-selected:shadow-[inset_0_-2px_var(--color-accent)]',
    boxed:
      '-ml-px border border-line bg-canvas px-4 py-2 first:ml-0 first:rounded-tl-md last:rounded-tr-md hover:bg-sunken ' +
      'aria-selected:relative aria-selected:border-t-accent aria-selected:border-b-transparent aria-selected:bg-surface ' +
      'aria-selected:text-accent aria-selected:shadow-[inset_0_1px_var(--color-accent)]',
  };

  readonly appearance = input<TabAppearance>('underline');

  protected readonly classes = computed(
    () =>
      'cursor-pointer whitespace-nowrap outline-none ' +
      'focus-visible:bg-sunken focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-inset ' +
      Tab.appearanceClasses[this.appearance()],
  );
}
