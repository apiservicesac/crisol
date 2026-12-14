import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { CollectionController } from '../collection/collectionController';
import { ActionSearchContext } from '../search/actionSearchContext';
import { GraphView } from './graphView';

@Component({
  selector: 'crisol-graph-collection-view',
  imports: [GraphView],
  template: `
    <crisol-graph-view
      [model]="collection.model()"
      [domain]="collection.domain()"
      [fields]="collection.fields()"
      [arch]="collection.viewArch()"
      [searchGroupBy]="collection.state().groupBy()"
      [context]="searchContext.context()"
      (drilled)="collection.openDrillDown($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GraphCollectionView {
  protected readonly collection = inject(CollectionController);
  protected readonly searchContext = inject(ActionSearchContext);
}
