import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Tab as AriaTab } from '@angular/aria/tabs';

export type TabAppearance = 'underline' | 'boxed';

/**
 * A tab of an `ngTabs` / `ngTabList` set (@angular/aria handles roles, selection and arrow keys). `underline` marks
 * the selected tab with the accent line (settings, dialogs); `boxed` is the form notebook's: every tab a bordered box
 * on the canvas, its label centred, the selected one on the view color with a 2 px accent top and text, joined to its
 * page.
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
      'relative top-px -ml-px inline-flex h-9.5 items-center border border-b-0 border-line bg-canvas px-4 text-ink transition-colors duration-120 ' +
      'first:ml-0 first:rounded-tl-md last:rounded-tr-md hover:bg-sunken hover:text-accent ' +
      'aria-selected:z-1 aria-selected:h-[39px] aria-selected:border-t-transparent aria-selected:bg-surface ' +
      'aria-selected:text-accent aria-selected:before:absolute aria-selected:before:-inset-x-px ' +
      'aria-selected:before:-top-px aria-selected:before:h-0.5 aria-selected:before:rounded-t-[inherit] ' +
      "aria-selected:before:bg-accent aria-selected:before:content-['']",
  };

  readonly appearance = input<TabAppearance>('underline');

  protected readonly classes = computed(
    () =>
      'cursor-pointer whitespace-nowrap outline-none ' +
      'focus-visible:bg-sunken focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-inset ' +
      Tab.appearanceClasses[this.appearance()],
  );
}
