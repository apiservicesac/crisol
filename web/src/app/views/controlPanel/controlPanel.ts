import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

/**
 * The bar under the navbar of every view, on the canvas without a border, in three fixed zones: New, breadcrumbs and
 * actions; the search (at most 464 pixels); pager and view switcher. An empty zone keeps its column, so the end zone
 * always sits on the right. On phones the zones wrap into rows.
 */
@Component({
  selector: 'crisol-control-panel',
  template: `
    <div class="flex min-h-control min-w-0 items-center gap-2"><ng-content select="[panelStart]" /></div>
    <div class="hidden min-w-0 items-center justify-center gap-2 md:flex"><ng-content select="[panelCenter]" /></div>
    <div class="ml-auto flex items-center justify-end gap-2"><ng-content select="[panelEnd]" /></div>
  `,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ControlPanel {
  readonly centerWidth = input<'search' | 'auto'>('search');

  protected readonly classes = computed(
    () =>
      'relative flex shrink-0 flex-wrap items-center gap-2 px-3 pt-2.5 pb-3 md:grid md:gap-3 md:px-4 ' +
      (this.centerWidth() === 'search'
        ? 'md:grid-cols-[minmax(0,1fr)_minmax(280px,464px)_minmax(0,1fr)]'
        : 'md:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]'),
  );
}
