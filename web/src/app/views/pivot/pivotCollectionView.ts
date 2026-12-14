import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { CollectionController } from '../collection/collectionController';
import { ActionSearchContext } from '../search/actionSearchContext';
import { PivotView } from './pivotView';

@Component({
  selector: 'crisol-pivot-collection-view',
  imports: [PivotView],
  template: `
    <crisol-pivot-view
      [model]="collection.model()"
      [domain]="collection.domain()"
      [fields]="collection.fields()"
      [arch]="collection.viewArch()"
      [searchGroupBy]="collection.state().groupBy()"
      [groupableFields]="collection.groupableFields()"
      [context]="searchContext.context()"
      (drilled)="collection.openDrillDown($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PivotCollectionView {
  protected readonly collection = inject(CollectionController);
  protected readonly searchContext = inject(ActionSearchContext);
}
