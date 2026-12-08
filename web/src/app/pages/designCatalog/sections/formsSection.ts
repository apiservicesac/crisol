import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { FormView } from '../../../views/form/formView';
import { CatalogScreen } from '../catalogScreen';
import { CatalogSection } from '../catalogSection';
import { SampleActions } from '../sample/data/sampleActions';
import { SampleTrails } from '../sampleTrails';

/**
 * The real form view on sample records: a document with header buttons, statusbar, smart buttons and notebook; a
 * contact with avatar, radio, address groups and chatter; and a new record.
 */
@Component({
  selector: 'crisol-forms-section',
  imports: [CatalogScreen, CatalogSection, FormView],
  template: `
    <crisol-catalog-section sectionId="forms">
      <crisol-catalog-screen label="formDocument" height="xl">
        <crisol-form-view [trail]="orderTrail" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="formContact" height="xl">
        <crisol-form-view [trail]="contactTrail" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="formNew" height="lg">
        <crisol-form-view [trail]="newTrail" />
      </crisol-catalog-screen>
    </crisol-catalog-section>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormsSection {
  private readonly trails = inject(SampleTrails);
  protected readonly orderTrail = this.trails.trail(SampleActions.ordersGrouped, 1);
  protected readonly contactTrail = this.trails.trail(SampleActions.contacts, 1);
  protected readonly newTrail = this.trails.trail(SampleActions.contacts, 'new');
}
