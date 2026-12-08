import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Icon } from '../icon/icon';

export type SearchBoxAppearance = 'boxed' | 'pill' | 'bare';

/**
 * The frame of every search field: the magnifier, then the content (a `crisolSearchInput`, the search facets). `pill`
 * is the control panel's search: a rounded hairline that warms towards the accent under the pointer and takes the
 * accent and its ring with the focus; `boxed` the other search fields (settings, dialogs); `bare` the command
 * palette's.
 */
@Component({
  selector: '[crisol-search-box]',
  imports: [Icon],
  template: `<crisol-icon name="search" class="text-muted" [size]="iconSize()" /><ng-content />`,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchBox {
  private static readonly appearanceClasses: Record<SearchBoxAppearance, string> = {
    boxed:
      'h-control gap-1.5 rounded-md border border-line-strong bg-surface px-2.5 focus-within:border-accent ' +
      'focus-within:shadow-focus',
    pill:
      'h-control cursor-text gap-1.5 rounded-full border border-line-strong bg-surface pr-2.5 pl-3 ' +
      'hover:border-[color-mix(in_srgb,var(--color-accent)_45%,var(--color-line-strong))] ' +
      'focus-within:border-accent focus-within:shadow-focus focus-within:hover:border-accent',
    bare: 'h-13 gap-3 border-b border-line px-4.5',
  };

  readonly appearance = input<SearchBoxAppearance>('boxed');

  protected readonly classes = computed(
    () =>
      `relative flex w-full items-center transition-[border-color,box-shadow] duration-120 ` +
      SearchBox.appearanceClasses[this.appearance()],
  );
  protected readonly iconSize = computed(() => (this.appearance() === 'bare' ? 18 : 16));
}
