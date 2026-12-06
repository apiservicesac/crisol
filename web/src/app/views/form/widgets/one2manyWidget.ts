import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../../core/api/errorDescriber';
import { ModelApi } from '../../../core/api/modelApi';
import { isRecordObject } from '../../../core/api/narrow';
import { RecordApi } from '../../../core/api/recordApi';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { evaluateExpression } from '../../../core/expressions/expressionEvaluator';
import { isIconName, type IconName } from '../../../design/icon/iconSet';
import { IconButton } from '../../../design/iconButton/iconButton';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { ToastStore } from '../../../design/toast/toastStore';
import { ActionRunner } from '../../dialogs/actionRunner';
import { KanbanCard, type CardField } from '../../kanban/kanbanCard';
import { buildListColumns } from '../../list/listColumn';
import { ListEditing } from '../../list/listEditing';
import { ListView } from '../../list/listView';
import { archCapabilities } from '../../shared/archCapabilities';
import { childElements, fieldElements } from '../../shared/archQueries';
import { FormContext } from '../formContext';
import { FieldWidget } from './fieldWidget';

/**
 * A one2many as Odoo draws it: with `mode="kanban"` the lines are cards (with the object buttons of the kanban's
 * `<footer>`, such as a device's Log out), otherwise a list with the object buttons of the list on each line (an API
 * key's trash). The sub-view is the field's own `<list>` or `<kanban>`, else the related model's primary one. An
 * editable list (`editable="bottom"`) edits its lines in place, adds them with "Add a line" (the record pointing back
 * and the field's `context` defaults given) and deletes them with their trash; lines are saved at once, so the record
 * must be saved first.
 */
@Component({
  selector: 'crisol-one2many-widget',
  imports: [IconButton, KanbanCard, ListView, Skeleton, TranslocoPipe],
  template: `
    @if (lines.isPending() && ids().length > 0) {
      <crisol-skeleton class="my-3 h-4 w-1/2" />
    } @else if (kanban()) {
      @if (ids().length === 0) {
        <p class="px-3 py-4 text-muted">{{ 'values.none' | transloco }}</p>
      } @else {
        <div class="grid gap-2.5 sm:grid-cols-2 xl:grid-cols-3">
          @for (record of lines.data() ?? []; track record.id) {
            <crisol-kanban-card
              [model]="relation()"
              [record]="record"
              [fields]="cardFields()"
              [buttons]="cardButtons()"
            />
          }
        </div>
      }
    } @else if (ids().length === 0 && !editing()) {
      <p class="px-3 py-4 text-muted">{{ 'values.none' | transloco }}</p>
    } @else {
      <crisol-list-view
        [model]="relation()"
        [domain]="[]"
        [columns]="columns()"
        [optionalColumns]="[]"
        [shownOptional]="[]"
        [records]="lines.data() ?? []"
        [order]="''"
        [editing]="editing()"
        [arch]="subArch()"
        [fields]="relationFields.data() ?? {}"
        [addLineLabel]="editing() ? ('list.addLine' | transloco) : null"
        [addLineDisabled]="form.recordId() === null"
        [rowActions]="hasRowActions() ? rowActions : null"
      />
      <ng-template #rowActions let-record>
        @for (button of buttons(); track $index) {
          <button
            crisol-icon-button
            type="button"
            variant="ghost"
            size="sm"
            [icon]="buttonIcon(button)"
            [label]="button.attrs['string'] ?? button.attrs['name'] ?? ''"
            [disabled]="busy()"
            (click)="press(button, record.id)"
          ></button>
        }
        @if (deletable()) {
          <button
            crisol-icon-button
            type="button"
            variant="ghost"
            size="sm"
            icon="trash"
            [label]="'actions.delete' | transloco"
            [disabled]="busy()"
            (click)="remove(record.id)"
          ></button>
        }
      </ng-template>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class One2manyWidget extends FieldWidget {
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly actionRunner = inject(ActionRunner);
  private readonly queryClient = inject(QueryClient);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);
  private readonly transloco = inject(TranslocoService);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly kanban = computed(() => this.node().attrs['mode'] === 'kanban');
  private readonly subViewType = computed(() => (this.kanban() ? 'kanban' : 'list'));

  protected readonly ids = computed(() => {
    const value = this.value();
    const items: unknown[] = Array.isArray(value) ? value : [];
    return items.filter((item): item is number => typeof item === 'number');
  });
  protected readonly relationFields = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.relation()),
    enabled: this.relation() !== '',
  }));
  /** The field's own sub-view, when the arch writes one. */
  private readonly inlineArch = computed(
    () => childElements(this.node()).find((element) => element.tag === this.subViewType()) ?? null,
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
      ? buildListColumns(arch, fields, this.relation()).filter((column) => column.optional !== 'hide')
      : [];
  });
  protected readonly cardFields = computed<CardField[]>(() => {
    const arch = this.subArch();
    const fields = this.relationFields.data() ?? {};
    return arch && this.kanban()
      ? fieldElements(arch).flatMap((element) => {
          const name = element.attrs['name'] ?? '';
          const field = fields[name];
          return field
            ? [{ name, field, widget: element.attrs['widget'] ?? null, invisible: element.attrs['invisible'] }]
            : [];
        })
      : [];
  });
  protected readonly cardButtons = computed(() => {
    const arch = this.subArch();
    return arch
      ? childElements(arch)
          .filter((element) => element.tag === 'footer')
          .flatMap((footer) => childElements(footer).filter((element) => element.tag === 'button'))
      : [];
  });
  protected readonly buttons = computed(() => {
    const arch = this.subArch();
    return arch && !this.kanban()
      ? childElements(arch).filter((element) => element.tag === 'button' && element.attrs['type'] === 'object')
      : [];
  });

  /** The lines are edited in place when the list says so and the record may change. */
  private readonly inPlace = computed(() => {
    const arch = this.subArch();
    return arch !== null && !this.kanban() && !this.readonly() && archCapabilities(arch).editable !== null;
  });
  protected readonly editing = computed(() => {
    const arch = this.subArch();
    const position = arch ? archCapabilities(arch).editable : null;
    return this.inPlace() && position ? new ListEditing(position, () => this.newLineValues()) : null;
  });
  protected readonly deletable = computed(() => {
    const arch = this.subArch();
    return this.inPlace() && arch !== null && archCapabilities(arch).delete;
  });
  protected readonly hasRowActions = computed(() => this.buttons().length > 0 || this.deletable());
  protected readonly busy = signal(false);

  protected readonly lines = injectQuery(() => {
    const names = this.kanban()
      ? this.cardFields().map((cardField) => cardField.name)
      : this.columns().flatMap((column) => [
          column.name,
          ...(column.field.depends ?? []).map((dependency) => One2manyWidget.firstHop(dependency)),
        ]);
    return {
      ...this.recordApi.readQuery(this.relation(), this.ids(), [...new Set(names)]),
      enabled: this.ids().length > 0 && names.length > 0,
    };
  });

  protected buttonIcon(button: ArchElement): IconName {
    const icon = button.attrs['icon'] ?? '';
    return isIconName(icon) ? icon : 'arrowRight';
  }

  protected async press(button: ArchElement, recordId: number): Promise<void> {
    const methodName = button.attrs['name'];
    if (!methodName) {
      return;
    }
    await this.run(async () => {
      const result = await this.recordApi.call(this.relation(), methodName, [recordId]);
      await this.actionRunner.run(result);
    });
  }

  protected async remove(recordId: number): Promise<void> {
    await this.run(async () => {
      await this.recordApi.unlink(this.relation(), [recordId]);
      this.toastStore.show('success', this.transloco.translate('form.deleted'));
    });
  }

  /** A new line: the record it belongs to, and the `default_<field>` values of the field's `context`. */
  private newLineValues(): RecordValues {
    const context = evaluateExpression(this.node().attrs['context'], this.form.state.values());
    const values = isRecordObject(context) ? FormContext.contextDefaults(context) : {};
    const inverse = this.field().relation_field;
    const recordId = this.form.recordId();
    return inverse && recordId !== null ? { ...values, [inverse]: recordId } : values;
  }

  private async run(operation: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    try {
      await operation();
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.relation()) });
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.form.model()) });
      this.busy.set(false);
    }
  }

  private static firstHop(dependency: string): string {
    return dependency.split('.')[0] ?? dependency;
  }
}
