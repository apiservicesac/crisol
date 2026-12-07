import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { Domain } from '../../core/api/types/domain';
import type { CollectionState } from './collectionState';
import type { SearchArch } from './searchArch';
import { SearchPanelSectionList } from './searchPanelSectionList';

/** Odoo's search panel (`<searchpanel>` of the search view): a sidebar of sections that filter the view. */
@Component({
  selector: 'crisol-search-panel',
  imports: [SearchPanelSectionList],
  template: `
    @for (section of arch().panelSections; track section.name) {
      <crisol-search-panel-section [model]="model()" [section]="section" [state]="state()" [domain]="domain()" />
    }
  `,
  host: { class: 'flex w-56 shrink-0 flex-col gap-5 overflow-y-auto border-r border-line bg-surface p-3' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchPanel {
  readonly model = input.required<string>();
  readonly arch = input.required<SearchArch>();
  readonly state = input.required<CollectionState>();
  readonly domain = input.required<Domain>();
}
