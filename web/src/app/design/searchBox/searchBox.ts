import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';

export type SearchBoxAppearance = 'boxed' | 'pill' | 'bare';

/**
 * The frame of every search field: the magnifier, then the content (a `crisolSearchInput`, the search facets). `pill`
 * is the control panel's search, as Odoo 20's; `boxed` the other search fields (settings, dialogs); `bare` the command
 * palette's.
 */
@Component({
  selector: '[crisol-search-box]',
  imports: [Icon],
  template: `<crisol-icon name="search" [class]="iconClass()" /><ng-content />`,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchBox {
  private static readonly appearanceClasses: Record<SearchBoxAppearance, string> = {
    boxed: 'h-control gap-2 rounded-md border border-line-strong bg-surface px-2.5 focus-within:border-accent',
    pill: 'h-control gap-2 rounded-full border border-line-strong bg-surface pl-4 focus-within:border-accent',
    bare: 'h-13 gap-2.5 border-b border-line px-4',
  };

  readonly appearance = input<SearchBoxAppearance>('boxed');

  protected readonly classes = computed(() => `flex items-center ${SearchBox.appearanceClasses[this.appearance()]}`);
  protected readonly iconClass = computed(() => (this.appearance() === 'boxed' ? 'text-subtle' : 'text-muted'));
}
