import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

/**
 * A component in one state, captioned with the state. `state` names a pseudo-class (`hover`, `focus`, `active`) the
 * screenshot tests force on the first control inside; a person sees it by pointing at the control.
 */
@Component({
  selector: 'crisol-catalog-specimen',
  imports: [TranslocoPipe],
  template: `
    <div class="flex min-h-10 flex-wrap items-center gap-2"><ng-content /></div>
    <p class="mt-1.5 text-2xs font-medium tracking-wide text-subtle uppercase">
      {{ 'designCatalog.states.' + label() | transloco }}
    </p>
  `,
  host: { class: 'block min-w-0', '[attr.data-catalog-state]': 'state()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CatalogSpecimen {
  readonly label = input.required<string>();
  readonly state = input<'hover' | 'focus' | 'active' | null>(null);
}
