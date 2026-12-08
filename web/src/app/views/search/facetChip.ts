import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';
import type { SearchFacet } from './searchFacet';

/**
 * A facet of the search pill: 22 pixels on the sunken tone, its kind's icon on an accent tile (filters, grouping,
 * favorite) or the searched field's name in grey, the values joined by «or», and the × that removes it.
 */
@Component({
  selector: 'crisol-facet-chip',
  imports: [Icon, TranslocoPipe],
  template: `
    @if (facet().icon; as icon) {
      <span class="grid h-full w-5.5 shrink-0 place-items-center bg-accent-soft text-accent">
        <crisol-icon [name]="icon" [size]="12" [strokeWidth]="2" />
      </span>
    }
    <span class="truncate px-1.5">
      @if (facet().label; as label) {
        <span class="text-subtle">{{ label }}</span>&nbsp;
      }
      @for (value of facet().values; track $index) {
        @if (!$first) {
          {{ ' ' + ('search.or' | transloco) + ' ' }}
        }
        {{ value }}
      }
    </span>
    <button
      type="button"
      class="grid h-full shrink-0 place-items-center px-1.25 text-muted hover:text-ink"
      [attr.aria-label]="'search.removeFacet' | transloco"
      (click)="removed.emit()"
    >
      <crisol-icon name="close" [size]="12" />
    </button>
  `,
  host: {
    class:
      'inline-flex h-5.5 max-w-[60%] shrink-0 items-center overflow-hidden rounded-sm bg-sunken text-sm whitespace-nowrap',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FacetChip {
  readonly facet = input.required<SearchFacet>();
  readonly removed = output();
}
