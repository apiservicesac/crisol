import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RecordMutations } from '../../core/data/recordMutations';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import type { SequenceChange } from './rowSequence';
import { Viewport } from '../../core/layout/viewport';
import { CollectionController } from '../collection/collectionController';
import { ListSkeleton } from './listSkeleton';
import { ListView } from './listView';
import { MobileListGroup } from './mobile/mobileListGroup';
import { MobileRecordRow } from './mobile/mobileRecordRow';

@Component({
  selector: 'crisol-list-collection-view',
  imports: [ListSkeleton, ListView, MobileListGroup, MobileRecordRow],
  templateUrl: './listCollectionView.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListCollectionView {
  protected readonly collection = inject(CollectionController);
  protected readonly viewport = inject(Viewport);
  private readonly mutations = inject(RecordMutations);
  private readonly errorReporter = inject(ErrorReporter);

  protected async resequence(field: string, changes: SequenceChange[]): Promise<void> {
    await this.errorReporter.attempt(() => this.mutations.resequence(this.collection.action().model, field, changes));
  }
}
