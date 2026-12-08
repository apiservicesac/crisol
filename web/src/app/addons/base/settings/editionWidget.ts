import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../core/api/recordApi';

/** Odoo's `res_config_edition`: the About block's version of Crisol ERP and its license. */
@Component({
  selector: 'crisol-edition-widget',
  imports: [TranslocoPipe],
  template: `
    <div class="border-l-2 border-line py-2 pl-4 md:col-span-2">
      <h3 class="text-lg font-semibold">Crisol ERP {{ version() }}</h3>
      <p class="mt-0.5 text-sm text-muted">
        {{ 'settings.license' | transloco }}
        <a class="underline" target="_blank" rel="noopener noreferrer" href="https://mozilla.org/MPL/2.0/">MPL-2.0</a>
      </p>
    </div>
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class EditionWidget {
  private readonly recordApi = inject(RecordApi);
  private readonly base = injectQuery(() =>
    this.recordApi.searchReadQuery('ir.module.module', {
      domain: [['name', '=', 'base']],
      fields: ['latest_version'],
      limit: 1,
      offset: 0,
    }),
  );
  protected readonly version = computed(() => {
    const version = this.base.data()?.records[0]?.['latest_version'];
    return typeof version === 'string' ? version : '';
  });
}
