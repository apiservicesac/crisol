import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { SettingsFormView } from '../../../views/settings/settingsFormView';
import { CatalogScreen } from '../catalogScreen';
import { CatalogSection } from '../catalogSection';
import { SampleActions } from '../sample/data/sampleActions';
import { SampleTrails } from '../sampleTrails';

/** The real settings screen on a sample settings model: its app, blocks and settings rows. */
@Component({
  selector: 'crisol-settings-section',
  imports: [CatalogScreen, CatalogSection, SettingsFormView],
  template: `
    <crisol-catalog-section sectionId="settings">
      <crisol-catalog-screen label="settings" height="xl">
        <crisol-settings-form-view [trail]="trail" />
      </crisol-catalog-screen>
    </crisol-catalog-section>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsSection {
  protected readonly trail = inject(SampleTrails).trail(SampleActions.settings);
}
