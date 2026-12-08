import { ChangeDetectionStrategy, Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { AppShell } from '../../shell/appShell';
import { SampleSections } from './sampleSections';
import { ShellSection } from './sections/shellSection';

/**
 * The design catalog (developer mode, `/crisol/design-catalog`): every component of the client, labelled and in each
 * of its states, drawn by the real components on sample data, to review the design and to screenshot.
 */
@Component({
  selector: 'crisol-design-catalog-page',
  imports: [AppShell, SampleSections, ShellSection, TranslocoPipe],
  template: `
    <crisol-app-shell>
      <div class="flex min-h-0 flex-1">
        <nav
          class="w-52 shrink-0 overflow-y-auto border-r border-line bg-surface p-3 max-md:hidden"
          [attr.aria-label]="'designCatalog.title' | transloco"
        >
          <p class="px-2 pb-2 text-sm font-semibold text-muted">{{ 'designCatalog.title' | transloco }}</p>
          @for (section of sections; track section) {
            <button
              type="button"
              class="block w-full rounded-sm px-2 py-1.5 text-left text-base text-ink hover:bg-sunken"
              (click)="show(section)"
            >
              {{ 'designCatalog.sections.' + section | transloco }}
            </button>
          }
        </nav>
        <div class="min-w-0 flex-1 overflow-y-auto px-4 py-6 md:px-8" data-catalog-scroll>
          <h1 class="text-2xl font-semibold tracking-tight">{{ 'designCatalog.title' | transloco }}</h1>
          <p class="mt-1 mb-8 max-w-3xl text-base text-muted">{{ 'designCatalog.intro' | transloco }}</p>
          <crisol-sample-sections />
          <crisol-shell-section class="mt-10 block" />
        </div>
      </div>
    </crisol-app-shell>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DesignCatalogPage {
  protected readonly sections = [
    'buttons',
    'controls',
    'fields',
    'forms',
    'collections',
    'settings',
    'overlays',
    'skeletons',
    'shell',
  ];

  protected show(section: string): void {
    document.getElementById(section)?.scrollIntoView({ block: 'start' });
  }
}
