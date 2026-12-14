import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { CollectionController } from '../collection/collectionController';
import { ActionSearchContext } from '../search/actionSearchContext';
import { CalendarView } from './calendarView';

@Component({
  selector: 'crisol-calendar-collection-view',
  imports: [CalendarView],
  template: `
    <crisol-calendar-view
      [model]="collection.model()"
      [domain]="collection.domain()"
      [fields]="collection.fields()"
      [arch]="collection.viewArch()"
      [context]="searchContext.context()"
      (opened)="collection.openRecord($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CalendarCollectionView {
  protected readonly collection = inject(CollectionController);
  protected readonly searchContext = inject(ActionSearchContext);
}
