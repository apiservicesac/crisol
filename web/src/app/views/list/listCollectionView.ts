import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { Viewport } from '../../core/layout/viewport';
import { CollectionController } from '../collection/collectionController';
import { ListSkeleton } from './listSkeleton';
import { ListView } from './listView';
import { MobileListGroup } from './mobile/mobileListGroup';
import { MobileRecordRow } from './mobile/mobileRecordRow';

/** The `list` view type of an action: the desktop list, or one row per record (or group) on a phone. */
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
}
