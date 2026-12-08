import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { SubViewLoader } from '../../../shared/subViewLoader';
import { RecordMutations } from '../../../../core/data/recordMutations';
import { TranslocoPipe } from '@jsverse/transloco';
import { ServerJson } from '../../../../core/api/serverJson';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Button } from '../../../../design/button/button';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { ActionService } from '../../../../core/actions/actionService';
import { KanbanCard } from '../../../kanban/kanbanCard';
import { ListView, type RecordOpening } from '../../../list/listView';
import { FieldWidget } from '../fieldWidget';
import { RecordAutocomplete } from './recordAutocomplete';

/**
 * Odoo's default many2many: the related records as a list (the field's own `<list>`, else the related model's
 * primary one), as the users of a group. A row opens its record in a dialog; while the form is editable, each row
 * has a remove button and "Add a line" picks another record. The ids are saved with the form. `mode="kanban"` shows
 * the records as read-only cards.
 */
@Component({
  selector: 'crisol-many2many-list-widget',
  imports: [Button, IconButton, KanbanCard, ListView, RecordAutocomplete, Skeleton, TranslocoPipe],
  template: `
    @if (subView.pending()) {
      <crisol-skeleton class="my-3 h-4 w-1/2" />
    } @else if (kanban()) {
      <div class="grid gap-2.5 sm:grid-cols-2">
        @for (record of subView.lines(); track record.id) {
          <crisol-kanban-card
            [model]="relation()"
            [record]="record"
            [fields]="subView.cardFields()"
            [openable]="false"
          />
        }
      </div>
    } @else if (ids().length > 0) {
      <crisol-list-view
        [model]="relation()"
        [domain]="[]"
        [columns]="columns()"
        [optionalColumns]="[]"
        [shownOptional]="[]"
        [records]="subView.lines()"
        [order]="''"
        [arch]="subView.arch()"
        [fields]="subView.fields()"
        [rowActions]="readonly() ? null : rowActions"
        (opened)="open($event)"
      />
      <ng-template #rowActions let-record>
        <button
          crisol-icon-button
          type="button"
          variant="ghost"
          size="sm"
          icon="close"
          [label]="'many2many.removeLine' | transloco"
          (click)="remove(record.id)"
        ></button>
      </ng-template>
    } @else {
      <p class="px-3 py-4 text-muted">{{ 'values.none' | transloco }}</p>
    }
    @if (!readonly() && !kanban()) {
      @if (adding()) {
        <crisol-record-autocomplete
          class="mt-2 block max-w-96"
          [relation]="relation()"
          [inputId]="inputId()"
          [excludedIds]="ids()"
          [placeholder]="'many2many.add' | transloco"
          (selected)="add($event)"
        />
      } @else {
        <button crisol-button type="button" variant="ghost" class="mt-1" (click)="adding.set(true)">
          {{ 'list.addLine' | transloco }}
        </button>
      }
    }
  `,
  providers: [SubViewLoader],
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2manyListWidget extends FieldWidget {
  private readonly actionService = inject(ActionService);
  private readonly mutations = inject(RecordMutations);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly ids = computed(() => ServerJson.relationIds(this.value()));
  /** `mode="kanban"`: the records as cards, read-only (the modules an uninstall takes along). */
  protected readonly kanban = computed(() => this.node().attrs['mode'] === 'kanban');
  protected readonly adding = signal(false);

  protected readonly subView = inject(SubViewLoader);
  /** The related records are only listed here: none is edited in place. */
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
      type: 'ir.actions.act_window',
      res_model: this.relation(),
      res_id: opening.recordId,
      name: this.field().string,
      target: 'new',
      views: [[false, 'form']],
    });
    await this.mutations.refresh(this.relation());
  }
}
