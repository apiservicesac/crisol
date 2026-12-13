import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { SubViewLoader } from '../../../shared/subViewLoader';
import { RecordMutations } from '../../../../core/data/recordMutations';
import { TranslocoPipe } from '@jsverse/transloco';
import { ServerJson } from '../../../../core/api/serverJson';
import type { Many2oneValue } from '../../../../core/api/types/many2oneValue';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { ActionService } from '../../../../core/actions/actionService';
import { KanbanCard } from '../../../kanban/kanbanCard';
import { ListView, type RecordOpening } from '../../../list/listView';
import { FieldWidget } from '../fieldWidget';
import { RecordAutocomplete } from './recordAutocomplete';
import { MethodActionType } from '../../../../core/api/types/methodActionType';

@Component({
  selector: 'crisol-many2many-list-widget',
  imports: [IconButton, KanbanCard, ListView, RecordAutocomplete, Skeleton, TranslocoPipe],
  templateUrl: './many2manyListWidget.html',
  providers: [SubViewLoader],
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2manyListWidget extends FieldWidget {
  private readonly actionService = inject(ActionService);
  private readonly mutations = inject(RecordMutations);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly ids = computed(() => ServerJson.relationIds(this.value()));
  protected readonly kanban = computed(() => this.node().attrs['mode'] === 'kanban');
  protected readonly adding = signal(false);

  protected readonly subView = inject(SubViewLoader);
  protected readonly columns = computed(() => this.subView.columns().map((column) => ({ ...column, editable: false })));

  constructor() {
    super();
    this.subView.follow({ relation: this.relation, node: this.node, ids: this.ids, kanban: this.kanban });
  }

  protected add(record: Many2oneValue): void {
    this.adding.set(false);
    this.setValue([...this.ids(), record[0]]);
  }

  protected remove(id: number): void {
    this.setValue(this.ids().filter((candidate) => candidate !== id));
  }

  protected async open(opening: RecordOpening): Promise<void> {
    await this.actionService.run({
      type: MethodActionType.window,
      res_model: this.relation(),
      res_id: opening.recordId,
      name: this.field().string,
      target: 'new',
      views: [[false, 'form']],
    });
    await this.mutations.refresh(this.relation());
  }
}
