import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { ActionPage } from '../../action/actionPage';
import { CatalogScreen } from '../catalogScreen';
import { CatalogSection } from '../catalogSection';
import { SampleActions } from '../sample/data/sampleActions';
import { SampleTrails } from '../sampleTrails';

/**
 * The real action screen (control panel, search, pager, view switcher) over sample records: a list with avatars,
 * tags and totals, a grouped list with badges and toggles, an editable list, kanban cards and columns, and the empty
 * view.
 */
@Component({
  selector: 'crisol-collections-section',
  imports: [ActionPage, CatalogScreen, CatalogSection],
  template: `
    <crisol-catalog-section sectionId="collections">
      <crisol-catalog-screen label="list">
        <crisol-action-page [trail]="contacts" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="listGrouped">
        <crisol-action-page [trail]="ordersGrouped" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="listEditable" height="md">
        <crisol-action-page [trail]="tags" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="kanban">
        <crisol-action-page [trail]="contactsKanban" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="kanbanGrouped">
        <crisol-action-page [trail]="ordersKanban" />
      </crisol-catalog-screen>
      <crisol-catalog-screen label="empty" height="md">
        <crisol-action-page [trail]="empty" />
      </crisol-catalog-screen>
    </crisol-catalog-section>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CollectionsSection {
  private readonly trails = inject(SampleTrails);
  protected readonly contacts = this.trails.trail(SampleActions.contacts);
  protected readonly ordersGrouped = this.trails.trail(SampleActions.ordersGrouped);
  protected readonly tags = this.trails.trail(SampleActions.tags);
  protected readonly contactsKanban = this.trails.trail(SampleActions.contactsKanban);
  protected readonly ordersKanban = this.trails.trail(SampleActions.ordersKanban);
  protected readonly empty = this.trails.trail(SampleActions.empty);
}
