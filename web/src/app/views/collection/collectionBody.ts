import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { AddonOutlet } from '../shared/addonOutlet';
import { CollectionController } from './collectionController';

/**
 * The records of a list or kanban action: its errors, the empty view (the action's help, or clearing the search),
 * else the component of its view type (`RegistryTokens.viewTypes`), which shows its own skeleton while loading.
 */
@Component({
  selector: 'crisol-collection-body',
  imports: [AddonOutlet, Button, EmptyState, TranslocoPipe],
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
