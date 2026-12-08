import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { Viewport } from '../../core/layout/viewport';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { KanbanSkeleton } from '../kanban/kanbanSkeleton';
import { KanbanView } from '../kanban/kanbanView';
import { ListSelection } from '../list/listSelection';
import { ListSkeleton } from '../list/listSkeleton';
import { ListView, type RecordOpening } from '../list/listView';
import { MobileListGroup } from '../list/mobile/mobileListGroup';
import { MobileRecordRow } from '../list/mobile/mobileRecordRow';
import { CollectionController } from './collectionController';

/**
 * The records of a list or kanban action: its skeleton while loading, its errors, the empty view (the action's help,
 * or clearing the search), else the kanban, the phone rows or the desktop list.
 */
@Component({
  selector: 'crisol-collection-body',
  imports: [
    Button,
    EmptyState,
    KanbanSkeleton,
    KanbanView,
    ListSkeleton,
    ListView,
    MobileListGroup,
    MobileRecordRow,
    TranslocoPipe,
  ],
  templateUrl: './collectionBody.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CollectionBody {
  protected readonly collection = inject(CollectionController);
  protected readonly viewport = inject(Viewport);
  private readonly errorReporter = inject(ErrorReporter);

  readonly selection = input.required<ListSelection>();
  readonly opened = output<RecordOpening>();
  readonly created = output();

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }
}
