import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { RecordMutations } from '../../../../core/data/recordMutations';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ModelApi } from '../../../../core/api/modelApi';
import { relationIds } from '../../../../core/api/narrow';
import { RecordApi } from '../../../../core/api/recordApi';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import { Button } from '../../../../design/button/button';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { ActionService } from '../../../../core/actions/actionService';
import { buildCardFields } from '../../../kanban/cardFields';
import { KanbanCard } from '../../../kanban/kanbanCard';
import { buildListColumns } from '../../../list/listColumn';
import { ListView, type RecordOpening } from '../../../list/listView';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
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
    @if (lines.isPending() && ids().length > 0) {
      <crisol-skeleton class="my-3 h-4 w-1/2" />
    } @else if (kanban()) {
      <div class="grid gap-2.5 sm:grid-cols-2">
        @for (record of lines.data() ?? []; track record.id) {
          <crisol-kanban-card [model]="relation()" [record]="record" [fields]="cardFields()" [openable]="false" />
        }
      </div>
    } @else if (ids().length > 0) {
      <crisol-list-view
        [model]="relation()"
        [domain]="[]"
        [columns]="columns()"
        [optionalColumns]="[]"
        [shownOptional]="[]"
        [records]="lines.data() ?? []"
        [order]="''"
        [arch]="subArch()"
        [fields]="relationFields.data() ?? {}"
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
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2manyListWidget extends FieldWidget {
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly actionService = inject(ActionService);
  private readonly mutations = inject(RecordMutations);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly ids = computed(() => relationIds(this.value()));
  /** `mode="kanban"`: the records as cards, read-only (the modules an uninstall takes along). */
  protected readonly kanban = computed(() => this.node().attrs['mode'] === 'kanban');
  private readonly subViewType = computed(() => (this.kanban() ? 'kanban' : 'list'));
  protected readonly adding = signal(false);

  protected readonly relationFields = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.relation()),
    enabled: this.relation() !== '',
  }));
  private readonly inlineArch = computed(
    () => ArchElementReader.children(this.node()).find((element) => element.tag === this.subViewType()) ?? null,
  );
  private readonly relationView = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.relation(), this.subViewType()),
    enabled: this.relation() !== '' && this.inlineArch() === null,
  }));
  protected readonly subArch = computed(() => this.inlineArch() ?? this.relationView.data()?.arch ?? null);
  protected readonly columns = computed(() => {
    const arch = this.subArch();
    const fields = this.relationFields.data();
    return arch && fields && !this.kanban()
      ? buildListColumns(arch, fields, this.relation())
          .filter((column) => column.optional !== 'hide')
          .map((column) => ({ ...column, editable: false }))
      : [];
  });
  protected readonly cardFields = computed(() => {
    const arch = this.subArch();
    return arch && this.kanban() ? buildCardFields(arch, this.relationFields.data() ?? {}) : [];
  });
  protected readonly lines = injectQuery(() => {
    const names = this.kanban()
      ? this.cardFields().map((cardField) => cardField.name)
      : this.columns().map((column) => column.name);
    return {
      ...this.recordApi.readQuery(this.relation(), this.ids(), names),
      enabled: this.ids().length > 0 && names.length > 0,
    };
  });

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
