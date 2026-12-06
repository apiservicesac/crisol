import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ClientViewType } from '../../core/api/types/clientViewType';
import type { ResolvedStackEntry } from '../../shell/router/resolvedStackEntry';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { isCollectionViewType } from '../controlPanel/collectionState';
import { CollectionStateStore } from '../controlPanel/collectionStateStore';
import { ControlPanel } from '../controlPanel/controlPanel';
import { injectTrailBreadcrumbs } from '../controlPanel/trailBreadcrumbs';
import { ViewSwitcher } from '../controlPanel/viewSwitcher';
import { AccessExplain } from './accessExplain';
import { FieldMatrix } from './fieldMatrix';

/** An action shown through a screen the client draws: the field matrix or explain. */
@Component({
  selector: 'crisol-permission-screen',
  imports: [AccessExplain, Breadcrumbs, ControlPanel, FieldMatrix, ViewSwitcher],
  template: `
    <crisol-control-panel centerWidth="auto">
      <div panelStart class="flex min-w-0 items-center gap-2.5">
        <crisol-breadcrumbs [crumbs]="breadcrumbs()" />
      </div>
      <div panelEnd class="flex items-center gap-2">
        @if (viewTypes().length > 1) {
          <crisol-view-switcher
            [viewTypes]="viewTypes()"
            [active]="viewType()"
            (selected)="state().viewType.set($event)"
          />
        }
      </div>
    </crisol-control-panel>
    <div class="min-h-0 flex-1 overflow-auto p-3 md:p-4">
      @switch (viewType()) {
        @case ('field_matrix') {
          <crisol-field-matrix />
        }
        @case ('access_explain') {
          <crisol-access-explain />
        }
      }
    </div>
  `,
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PermissionScreen {
  private readonly stateStore = inject(CollectionStateStore);

  readonly trail = input.required<ResolvedStackEntry[]>();
  readonly viewType = input.required<ClientViewType>();

  private readonly action = computed(() => {
    const top = this.trail().at(-1);
    if (!top) {
      throw new Error('A permission screen needs a stack');
    }
    return top.action;
  });
  protected readonly state = computed(() => this.stateStore.for(this.action().id));
  protected readonly viewTypes = computed(() => this.action().view_modes.filter(isCollectionViewType));
  protected readonly breadcrumbs = injectTrailBreadcrumbs(
    this.trail,
    computed(() => this.action().name),
  );
}
