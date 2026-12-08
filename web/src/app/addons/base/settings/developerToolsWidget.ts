import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { SearchText } from '../../../core/format/searchText';
import { DeveloperModeStore } from '../../../core/preferences/developerModeStore';
import { LocaleStore } from '../../../core/i18n/localeStore';
import { Icon } from '../../../design/icon/icon';
import { HighlightText } from '../../../views/settings/highlightText';
import { SettingsContext } from '../../../views/settings/settingsContext';

/** Odoo's `res_config_dev_tool`: the Developer Tools block, to turn developer mode on or off in this browser. */
@Component({
  selector: 'crisol-developer-tools-widget',
  imports: [HighlightText, Icon, TranslocoPipe],
  template: `
    @if (visible()) {
      <div id="developer_tool">
        <h2 class="border-b border-line bg-sunken px-4 py-2.25 text-lg font-semibold md:px-8">
          <crisol-highlight-text [text]="'settings.developerTools' | transloco" />
        </h2>
        <div class="px-4 pt-3.5 pb-4 md:px-8 md:pt-5 md:pb-6.5">
          <div class="border-l-2 border-line py-2 pl-4">
            <button
              type="button"
              class="inline-flex items-center gap-1.5 font-medium text-accent hover:underline"
              (click)="developerMode.set(!developerMode.enabled())"
            >
              <crisol-icon name="arrowRight" [size]="15" /><crisol-highlight-text [text]="linkLabel()" />
            </button>
          </div>
        </div>
      </div>
    }
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DeveloperToolsWidget {
  protected readonly developerMode = inject(DeveloperModeStore);
  private readonly context = inject(SettingsContext);
  private readonly transloco = inject(TranslocoService);
  private readonly localeStore = inject(LocaleStore);

  protected readonly linkLabel = computed(() => {
    this.localeStore.uiLanguage();
    return this.transloco.translate(
      this.developerMode.enabled() ? 'settings.deactivateDeveloperMode' : 'settings.activateDeveloperMode',
    );
  });
  protected readonly visible = computed(() => {
    this.localeStore.uiLanguage();
    const title = this.transloco.translate('settings.developerTools');
    return SearchText.matchesSearch(`${title} ${this.linkLabel()}`, this.context.query());
  });
}
