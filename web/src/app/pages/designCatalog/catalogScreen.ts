import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

export type CatalogScreenHeight = 'md' | 'lg' | 'xl';

/** A whole screen of the client (a list, a form, settings) drawn in a frame of the given height. */
@Component({
  selector: 'crisol-catalog-screen',
  imports: [TranslocoPipe],
  template: `
    <p class="mb-1.5 text-2xs font-medium tracking-wide text-subtle uppercase">
      {{ 'designCatalog.screens.' + label() | transloco }}
    </p>
    <div [class]="frameClasses()">
      <ng-content />
    </div>
  `,
  host: { class: 'mb-6 block', '[attr.data-catalog-screen]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CatalogScreen {
  private static readonly heightClasses: Record<CatalogScreenHeight, string> = {
    md: 'h-[420px]',
    lg: 'h-[620px]',
    xl: 'h-[860px]',
  };

  readonly label = input.required<string>();
  readonly height = input<CatalogScreenHeight>('lg');

  protected readonly frameClasses = computed(
    () =>
      'flex flex-col overflow-hidden rounded-xl border border-line bg-canvas ' +
      CatalogScreen.heightClasses[this.height()],
  );
}
