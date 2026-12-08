import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { SubViewLoader } from '../../../shared/subViewLoader';
import { ScreenTrail } from '../../../../core/router/screenTrail';
import { RecordButtonHost } from '../../../../core/actions/recordButtonHost';
import { ArchButtonRunner } from '../../../../core/actions/archButtonRunner';
import { RecordMutations } from '../../../../core/data/recordMutations';
import { ActionContext } from '../../../../core/actions/actionContext';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ErrorReporter } from '../../../../core/feedback/errorReporter';
import { ServerJson } from '../../../../core/api/serverJson';
import type { RecordValues } from '../../../../core/api/types/recordValues';
import type { ArchElement } from '../../../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../../../core/arch/expressions/expressionEvaluator';
import { isIconName, type IconName } from '../../../../design/icon/iconSet';
import { Button } from '../../../../design/button/button';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { Skeleton } from '../../../../design/skeleton/skeleton';
import { ToastStore } from '../../../../core/feedback/toastStore';
import { ActionService } from '../../../../core/actions/actionService';
import { KanbanCard } from '../../../kanban/kanbanCard';
import { ListEditing } from '../../../list/editing/listEditing';
import { ListView } from '../../../list/listView';
import { ArchCapabilities } from '../../../../core/arch/archCapabilities';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { FieldWidget } from '../fieldWidget';

/**
 * A one2many as Odoo draws it: with `mode="kanban"` the lines are cards (with the object buttons of the kanban's
 * `<footer>`, such as a device's Log out) that open in a dialog with the field's own `<form>` (else the related
 * model's), and "Add" opens a new line there with the field's `context` defaults; otherwise a list with the object buttons of the list on each line (an API
 * key's trash). The sub-view is the field's own `<list>` or `<kanban>`, else the related model's primary one. An
 * editable list (`editable="bottom"`) edits its lines in place, adds them with "Add a line" (the record pointing back
 * and the field's `context` defaults given) and deletes them with their trash; lines are saved at once, so the record
 * must be saved first.
 */
@Component({
  selector: 'crisol-one2many-widget',
  imports: [Button, IconButton, KanbanCard, ListView, Skeleton, TranslocoPipe],
  template: `
    @if (subView.pending()) {
      <crisol-skeleton class="my-3 h-4 w-1/2" />
    } @else if (kanban()) {
      @if (addable()) {
        <button
          crisol-button
          type="button"
          variant="secondary"
          class="mb-2.5"
          [disabled]="busy() || form.recordId() === null"
          (click)="openLine(null)"
        >
          {{ 'form.add' | transloco }}
        </button>
      }
      @if (ids().length === 0) {
        <p class="px-3 py-4 text-muted">{{ 'values.none' | transloco }}</p>
      } @else {
        <div class="grid gap-2.5 sm:grid-cols-2 xl:grid-cols-3">
          @for (record of subView.lines(); track record.id) {
            <crisol-kanban-card
              [model]="relation()"
              [record]="record"
              [fields]="cardFields()"
              [buttons]="cardButtons()"
              (opened)="openable() && openLine(record.id)"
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
        [records]="subView.lines()"
        [order]="''"
        [editing]="editing()"
        [arch]="subArch()"
        [fields]="subView.fields()"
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
  providers: [SubViewLoader],
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class One2manyWidget extends FieldWidget {
  private readonly actionService = inject(ActionService);
  private readonly mutations = inject(RecordMutations);
  private readonly runner = inject(ArchButtonRunner);
  private readonly screenTrail = inject(ScreenTrail);
  private readonly toastStore = inject(ToastStore);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly transloco = inject(TranslocoService);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly kanban = computed(() => this.node().attrs['mode'] === 'kanban');

  protected readonly ids = computed(() => ServerJson.relationIds(this.value()));
  protected readonly subView = inject(SubViewLoader);
  protected readonly subArch = this.subView.arch;
  protected readonly columns = this.subView.columns;
  protected readonly cardFields = this.subView.cardFields;
  protected readonly cardButtons = this.subView.cardButtons;
  protected readonly buttons = computed(() => {
    const arch = this.subArch();
    return arch && !this.kanban()
      ? ArchElementReader.children(arch).filter(
          (element) => element.tag === 'button' && element.attrs['type'] === 'object',
        )
      : [];
  });

  /** The lines are edited in place when the list says so and the record may change. */
  private readonly inPlace = computed(() => {
    const arch = this.subArch();
    return arch !== null && !this.kanban() && !this.readonly() && ArchCapabilities.of(arch).editable !== null;
  });
  protected readonly editing = computed(() => {
    const arch = this.subArch();
    const position = arch ? ArchCapabilities.of(arch).editable : null;
    return this.inPlace() && position ? new ListEditing(position, () => this.newLineValues()) : null;
  });
  protected readonly deletable = computed(() => {
    const arch = this.subArch();
    return this.inPlace() && arch !== null && ArchCapabilities.of(arch).delete;
  });
  /** Cards open their line in a dialog with the field's own `<form>`, else the related model's primary form. */
  private readonly lineFormArch = computed(
    () => ArchElementReader.children(this.node()).find((element) => element.tag === 'form') ?? null,
  );
  /** Odoo's `can_open="0"` keeps the cards closed (a device). */
  protected readonly openable = computed(() => ArchCapabilities.of(this.subArch()).open);
  /** "Add" above the cards, when the record may change and the kanban allows creating. */
  protected readonly addable = computed(() => {
    const arch = this.subArch();
    return this.kanban() && !this.readonly() && arch !== null && ArchCapabilities.of(arch).create;
  });
  protected readonly hasRowActions = computed(() => this.buttons().length > 0 || this.deletable());
  protected readonly busy = signal(false);

  constructor() {
    super();
    this.subView.follow({ relation: this.relation, node: this.node, ids: this.ids, kanban: this.kanban });
  }

  protected buttonIcon(button: ArchElement): IconName {
    const icon = button.attrs['icon'] ?? '';
    return isIconName(icon) ? icon : 'arrowRight';
  }

  /** A line's own button (an API key's trash) runs on the line, as a card's; the record's lines refresh after. */
  protected async press(button: ArchElement, recordId: number): Promise<void> {
    const host = new RecordButtonHost(
      this.mutations,
      () => this.relation(),
      () => recordId,
      () => this.screenTrail.entries(),
    );
    const line = this.subView.lines().find((record) => record.id === recordId) ?? { id: recordId };
    await this.run(() => this.runner.run(button, line, host));
  }

  /** Opens a line (null: a new one, with the field's `context` defaults and the record) in a dialog. */
  protected async openLine(recordId: number | null): Promise<void> {
    await this.run(async () => {
      await this.actionService.openFormDialog({
        model: this.relation(),
        resId: recordId,
        title: this.field().string,
        context: recordId === null ? this.newLineContext() : {},
        viewXmlId: null,
        arch: this.lineFormArch(),
        recordDialog: true,
      });
    });
  }

  protected async remove(recordId: number): Promise<void> {
    await this.run(async () => {
      await this.mutations.unlink(this.relation(), [recordId]);
      this.toastStore.show('success', this.transloco.translate('form.deleted'));
    });
  }

  /** A new line: the record it belongs to, and the `default_<field>` values of the field's `context`. */
  private newLineValues(): RecordValues {
    const values = this.fieldContext().defaults();
    const inverse = this.field().relation_field;
    const recordId = this.form.recordId();
    return inverse && recordId !== null ? { ...values, [inverse]: recordId } : values;
  }

  /** The context of a new line: the field's `context` and the record it belongs to, as `default_` values. */
  private newLineContext(): Record<string, unknown> {
    const inverse = this.field().relation_field;
    const recordId = this.form.recordId();
    const context = this.fieldContext();
    return (inverse && recordId !== null ? context.withDefaults({ [inverse]: recordId }) : context).values;
  }

  /** The field's `context` attribute, evaluated on the record. */
  private fieldContext(): ActionContext {
    return ActionContext.of(
      ExpressionEvaluator.evaluateExpression(this.node().attrs['context'], this.form.state.values()),
    );
  }

  /** Runs a change of the lines, then refreshes them and the record (its computed fields may follow them). */
  private async run(operation: () => Promise<void>): Promise<void> {
    await this.errorReporter.attempt(operation, this.busy);
    await this.mutations.refresh(this.relation());
    await this.mutations.refresh(this.form.model());
  }
}
