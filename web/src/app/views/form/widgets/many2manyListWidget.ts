import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ModelApi } from '../../../core/api/modelApi';
import { relationIds } from '../../../core/api/narrow';
import { RecordApi } from '../../../core/api/recordApi';
import type { Many2oneValue } from '../../../core/api/types/recordValues';
import { Button } from '../../../design/button/button';
import { IconButton } from '../../../design/iconButton/iconButton';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { ActionRunner } from '../../dialogs/actionRunner';
import { buildListColumns } from '../../list/listColumn';
import { ListView, type RecordOpening } from '../../list/listView';
import { childElements } from '../../shared/archQueries';
import { FieldWidget } from './fieldWidget';
import { RecordAutocomplete } from './recordAutocomplete';

/**
 * Odoo's default many2many: the related records as a list (the field's own `<list>`, else the related model's
 * primary one), as the users of a group. A row opens its record in a dialog; while the form is editable, each row
 * has a remove button and "Add a line" picks another record. The ids are saved with the form.
 */
@Component({
  selector: 'crisol-many2many-list-widget',
  imports: [Button, IconButton, ListView, RecordAutocomplete, Skeleton, TranslocoPipe],
  template: `
    @if (lines.isPending() && ids().length > 0) {
      <crisol-skeleton class="my-3 h-4 w-1/2" />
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
    @if (!readonly()) {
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
  private readonly actionRunner = inject(ActionRunner);
  private readonly queryClient = inject(QueryClient);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly ids = computed(() => relationIds(this.value()));
  protected readonly adding = signal(false);

  protected readonly relationFields = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.relation()),
    enabled: this.relation() !== '',
  }));
  private readonly inlineArch = computed(
    () => childElements(this.node()).find((element) => element.tag === 'list') ?? null,
  );
  private readonly relationView = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.relation(), 'list'),
    enabled: this.relation() !== '' && this.inlineArch() === null,
  }));
  protected readonly subArch = computed(() => this.inlineArch() ?? this.relationView.data()?.arch ?? null);
  protected readonly columns = computed(() => {
    const arch = this.subArch();
    const fields = this.relationFields.data();
    return arch && fields
      ? buildListColumns(arch, fields, this.relation())
          .filter((column) => column.optional !== 'hide')
          .map((column) => ({ ...column, editable: false }))
      : [];
  });
  protected readonly lines = injectQuery(() => {
    const names = this.columns().map((column) => column.name);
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
    await this.actionRunner.run({
      type: 'ir.actions.act_window',
      res_model: this.relation(),
      res_id: opening.recordId,
      name: this.field().string,
      target: 'new',
      views: [[false, 'form']],
    });
    await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.relation()) });
  }
}
