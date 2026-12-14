import { NgComponentOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { KanbanSkeleton } from '../kanban/kanbanSkeleton';
import { ListSkeleton } from '../list/listSkeleton';
import { CollectionController } from './collectionController';

@Component({
  selector: 'crisol-collection-body',
  imports: [Button, EmptyState, KanbanSkeleton, ListSkeleton, NgComponentOutlet, TranslocoPipe],
  templateUrl: './collectionBody.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CollectionBody {
  protected readonly collection = inject(CollectionController);
  private readonly errorReporter = inject(ErrorReporter);

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }
}
