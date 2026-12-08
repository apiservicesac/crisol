import { ChangeDetectionStrategy, Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../../design/button/button';
import { EmptyState } from '../../../design/emptyState/emptyState';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { FormSkeleton } from '../../../views/form/formSkeleton';
import { KanbanSkeleton } from '../../../views/kanban/kanbanSkeleton';
import { ListSkeleton } from '../../../views/list/listSkeleton';
import { CatalogSection } from '../catalogSection';
import { CatalogSpecimen } from '../catalogSpecimen';

/** What shows while a screen loads (the skeletons of each view) and when it has nothing or failed. */
@Component({
  selector: 'crisol-skeletons-section',
  imports: [
    Button,
    CatalogSection,
    CatalogSpecimen,
    EmptyState,
    FormSkeleton,
    KanbanSkeleton,
    ListSkeleton,
    Skeleton,
    TranslocoPipe,
  ],
  template: `
    <crisol-catalog-section sectionId="skeletons">
      <div class="grid gap-4 xl:grid-cols-2">
        <div class="rounded-lg border border-line bg-canvas p-4">
          <crisol-catalog-specimen label="listSkeleton"
            ><crisol-list-skeleton class="w-full"
          /></crisol-catalog-specimen>
        </div>
        <div class="rounded-lg border border-line bg-canvas p-4">
          <crisol-catalog-specimen label="kanbanSkeleton">
            <crisol-kanban-skeleton class="w-full" />
          </crisol-catalog-specimen>
        </div>
        <div class="rounded-lg border border-line bg-canvas p-4 xl:col-span-2">
          <crisol-catalog-specimen label="formSkeleton"
            ><crisol-form-skeleton class="w-full"
          /></crisol-catalog-specimen>
        </div>
        <div class="rounded-lg border border-line bg-surface p-4">
          <crisol-catalog-specimen label="lines">
            <div class="flex w-full flex-col gap-2">
              <crisol-skeleton class="h-4 w-2/3" />
              <crisol-skeleton class="h-4 w-1/2" />
              <crisol-skeleton class="h-8 w-full" />
            </div>
          </crisol-catalog-specimen>
        </div>
        <div class="rounded-lg border border-line bg-surface">
          <crisol-empty-state
            [title]="'designCatalog.sample.help.title' | transloco"
            [description]="'designCatalog.sample.help.description' | transloco"
          >
            <button crisol-button type="button" variant="primary" icon="plus">{{ 'common.new' | transloco }}</button>
          </crisol-empty-state>
        </div>
        <div class="rounded-lg border border-line bg-surface">
          <crisol-empty-state
            icon="error"
            tone="danger"
            [title]="'errors.recordsTitle' | transloco"
            [description]="'designCatalog.sample.toasts.danger' | transloco"
          >
            <button crisol-button type="button">{{ 'common.retry' | transloco }}</button>
          </crisol-empty-state>
        </div>
      </div>
    </crisol-catalog-section>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SkeletonsSection {}
