import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import type { Domain } from '../../core/api/types/domain';
import { Icon } from '../../design/icon/icon';
import { Skeleton } from '../../design/skeleton/skeleton';
import { ActionSearchContext } from './actionSearchContext';
import type { CollectionState } from './collectionState';
import type { SearchPanelSection } from './searchArch';
import { ScreenLoads } from '../shared/screenLoads';

/** A value of a search panel section: the record (or option) and how many records have it. */
interface PanelValue {
  value: number | string;
  label: string;
  count: number;
}

/**
 * One section of Odoo's search panel: All, then each value of the field with its count among the records the search
 * finds; picking one filters the view.
 */
@Component({
  selector: 'crisol-search-panel-section',
  imports: [Icon, Skeleton, TranslocoPipe],
  template: `
    <h3
      class="relative flex items-center gap-1.5 px-2 pt-1.5 pb-2 text-xs font-semibold tracking-[0.04em] text-muted uppercase"
    >
      <crisol-icon name="folder" [size]="14" />{{ section().label }}<ng-content />
    </h3>
    <ul class="flex flex-col">
      <li>
        <button type="button" [class]="itemClasses(selected() === null)" (click)="pick(null)">
          {{ 'searchPanel.all' | transloco }}
        </button>
      </li>
      @if (groups.isPending()) {
        <li class="px-2 py-1.5"><crisol-skeleton class="h-3.5 w-2/3" /></li>
      }
      @for (entry of values(); track entry.value) {
        <li>
          <button type="button" [class]="itemClasses(selected() === entry.value)" (click)="pick(entry.value)">
            <span class="truncate">{{ entry.label }}</span>
            <span class="text-xs text-subtle tabular-nums">{{ entry.count }}</span>
          </button>
        </li>
      }
    </ul>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchPanelSectionList {
  private readonly recordApi = inject(RecordApi);
  private readonly searchContext = inject(ActionSearchContext, { optional: true });

  readonly model = input.required<string>();
  readonly section = input.required<SearchPanelSection>();
  readonly state = input.required<CollectionState>();
  /** What the search finds without the panel, so the counts follow the other facets. */
  readonly domain = input.required<Domain>();

  protected readonly groups = injectQuery(() =>
    this.recordApi.readGroupQuery(this.model(), {
      domain: this.domain(),
      groupby: this.section().name,
      aggregates: [],
      context: this.searchContext?.context() ?? {},
    }),
  );

  constructor() {
    ScreenLoads.holdWhile(computed(() => this.groups.isLoading()));
  }
  protected readonly values = computed<PanelValue[]>(() =>
    (this.groups.data()?.groups ?? []).flatMap((group) => {
      const value = Array.isArray(group.value) ? group.value[0] : group.value;
      return typeof value === 'number' || typeof value === 'string'
        ? [{ value, label: group.label, count: group.count }]
        : [];
    }),
  );
  protected readonly selected = computed(() => this.state().panelValues()[this.section().name] ?? null);

  protected pick(value: number | string | null): void {
    this.state().selectPanelValue(this.section().name, value);
  }

  protected itemClasses(active: boolean): string {
    return (
      'flex h-8 w-full items-center justify-between gap-2 rounded-md px-2 text-left transition-colors duration-120 ' +
      (active ? 'bg-accent-soft font-medium text-accent' : 'text-ink hover:bg-hover')
    );
  }
}
