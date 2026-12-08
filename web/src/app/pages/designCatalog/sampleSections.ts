import { ChangeDetectionStrategy, Component } from '@angular/core';
import { SampleBackendProviders } from './sample/sampleBackendProviders';
import { SampleTrails } from './sampleTrails';
import { ButtonsSection } from './sections/buttonsSection';
import { CollectionsSection } from './sections/collectionsSection';
import { ControlsSection } from './sections/controlsSection';
import { FieldsSection } from './sections/fieldsSection';
import { FormsSection } from './sections/formsSection';
import { OverlaysSection } from './sections/overlaysSection';
import { SettingsSection } from './sections/settingsSection';
import { SkeletonsSection } from './sections/skeletonsSection';

/** The sections drawn on sample data: everything below reads the in-memory sample backend instead of the server. */
@Component({
  selector: 'crisol-sample-sections',
  imports: [
    ButtonsSection,
    CollectionsSection,
    ControlsSection,
    FieldsSection,
    FormsSection,
    OverlaysSection,
    SettingsSection,
    SkeletonsSection,
  ],
  providers: [...SampleBackendProviders.provide(), SampleTrails],
  template: `
    <crisol-buttons-section />
    <crisol-controls-section />
    <crisol-fields-section />
    <crisol-forms-section />
    <crisol-collections-section />
    <crisol-settings-section />
    <crisol-overlays-section />
    <crisol-skeletons-section />
  `,
  host: { class: 'flex flex-col gap-10' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SampleSections {}
