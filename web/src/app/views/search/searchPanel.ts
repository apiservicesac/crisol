import { ChangeDetectionStrategy, Component, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { Domain } from '../../core/api/types/domain';
import { Icon } from '../../design/icon/icon';
import type { CollectionState } from './collectionState';
import type { SearchArch } from './searchArch';
import { SearchPanelSectionList } from './searchPanelSectionList';

/**
 * Odoo's search panel (`<searchpanel>` of the search view): a 224 pixel sidebar of sections that filter the view,
 * folded to a 40 pixel strip by the «<» of its first heading.
 */
@Component({
  selector: 'crisol-search-panel',
  imports: [Icon, SearchPanelSectionList, TranslocoPipe],
  template: `
    @if (collapsed()) {
      <button
        type="button"
        class="grid size-7 place-items-center rounded-md text-muted hover:bg-hover hover:text-ink"
        [attr.aria-label]="'searchPanel.expand' | transloco"
        [attr.title]="'searchPanel.expand' | transloco"
        [attr.aria-expanded]="false"
        (click)="collapsed.set(false)"
      >
        <crisol-icon name="chevronRight" [size]="16" />
      </button>
    } @else {
      @for (section of arch().panelSections; track section.name; let first = $first) {
        <crisol-search-panel-section [model]="model()" [section]="section" [state]="state()" [domain]="domain()">
          @if (first) {
            <button
              type="button"
              class="absolute top-1/2 -right-0.5 grid size-6 -translate-y-1/2 place-items-center rounded-md text-muted
                hover:bg-hover hover:text-ink"
              [attr.aria-label]="'searchPanel.collapse' | transloco"
              [attr.title]="'searchPanel.collapse' | transloco"
              [attr.aria-expanded]="true"
              (click)="collapsed.set(true)"
            >
              <crisol-icon name="chevronLeft" [size]="14" />
            </button>
          }
        </crisol-search-panel-section>
      }
    }
  `,
  host: {
    class: 'sticky top-0 flex shrink-0 flex-col self-stretch overflow-y-auto border-r border-line bg-surface',
    '[class]': "collapsed() ? 'w-10 px-1.5 pt-2.5' : 'w-56 gap-3.5 pt-2.5 pr-2 pb-6 pl-3'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchPanel {
  readonly model = input.required<string>();
  readonly arch = input.required<SearchArch>();
  readonly state = input.required<CollectionState>();
  readonly domain = input.required<Domain>();
  protected readonly collapsed = signal(false);
}
