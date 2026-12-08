import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { CollectionController } from '../collection/collectionController';
import { KanbanSkeleton } from './kanbanSkeleton';
import { KanbanView } from './kanbanView';

/** The `kanban` view type of an action: its cards, in columns when grouped. */
@Component({
  selector: 'crisol-kanban-collection-view',
  imports: [KanbanSkeleton, KanbanView],
  templateUrl: './kanbanCollectionView.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanCollectionView {
  protected readonly collection = inject(CollectionController);
}
