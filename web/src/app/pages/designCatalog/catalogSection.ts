import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

/** One group of the design catalog: an anchor, its title, what it shows, and its specimens. */
@Component({
  selector: 'crisol-catalog-section',
  imports: [TranslocoPipe],
  template: `
    <h2 class="text-xl font-semibold tracking-tight">{{ 'designCatalog.sections.' + sectionId() | transloco }}</h2>
    <p class="mt-1 mb-4 max-w-3xl text-base text-muted">
      {{ 'designCatalog.descriptions.' + sectionId() | transloco }}
    </p>
    <ng-content />
  `,
  host: {
    class: 'block scroll-mt-4 border-b border-line pb-10 last:border-b-0',
    '[id]': 'sectionId()',
    '[attr.data-catalog-section]': 'sectionId()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CatalogSection {
  readonly sectionId = input.required<string>();
}
