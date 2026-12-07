import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';
import type { SearchFacet } from './searchFacet';

@Component({
  selector: 'crisol-facet-chip',
  imports: [Icon, TranslocoPipe],
  template: `
    @if (facet().icon; as icon) {
      <crisol-icon [name]="icon" [size]="13" />
    }
    @if (facet().label; as label) {
      <span class="rounded-xs bg-accent px-1.25 py-px text-2xs text-on-accent">{{ label }}</span>
    }
    @for (value of facet().values; track $index) {
      @if (!$first) {
        <span class="font-normal opacity-70">{{ 'search.or' | transloco }}</span>
      }
      <span>{{ value }}</span>
    }
    <button
      type="button"
      class="px-1 font-bold opacity-70 hover:opacity-100"
      [attr.aria-label]="'search.removeFacet' | transloco"
      (click)="removed.emit()"
    >
      ×
    </button>
  `,
  host: {
    class:
      'inline-flex h-6 shrink-0 items-center gap-1.5 rounded-sm bg-accent-soft pr-1 pl-1.5 text-sm font-semibold whitespace-nowrap text-accent',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FacetChip {
  readonly facet = input.required<SearchFacet>();
  readonly removed = output();
}
