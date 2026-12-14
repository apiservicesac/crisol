import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, untracked } from '@angular/core';
import { FormSync } from '../../form/host/formSync';
import { ActionContext } from '../../../core/actions/actionContext';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../../core/api/types/serverRecord';
import type { ArchElement } from '../../../core/api/types/archElement';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { ToastStore } from '../../../core/feedback/toastStore';
import { FormContext } from '../../form/host/formContext';
import { RowHandle } from '../cells/rowHandle';
import { FieldNode } from '../../form/nodes/fieldNode';
import { RecordEditor } from '../../form/host/recordEditor';
import type { ListColumn } from '../listColumn';
import type { ListEditing } from './listEditing';

@Component({
  selector: 'tr[crisol-editable-row]',
  imports: [Checkbox, FieldNode, RowHandle],
  providers: [FormContext, FormSync, RecordEditor],
  template: `
    @if (leadingCell()) {
      <td class="h-row w-11 border-b border-line pl-4">
        @if (record() !== null) {
          <crisol-checkbox [checked]="selected()" (checkedChange)="toggled.emit($event)" />
        }
      </td>
    }
    @for (column of columns(); track column.name) {
      <td class="border-b border-line align-middle" [class]="column.handle ? '' : fieldCellClasses">
        @if (column.handle) {
          <crisol-row-handle />
        } @else {
          <crisol-field-node [node]="column.node" display="cell" />
        }
      </td>
    }
    <td class="border-b border-line"></td>
  `,
  host: {
    class: 'bg-accent-soft/40',
    '(keydown.enter)': 'saveOnEnter($event)',
    '(keydown.escape)': 'editing().close()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class EditableRow {
  /** Inline inputs keep 1px of padding for their underline: pulled back by it, their text sits where the read row's does. */
  protected readonly fieldCellClasses =
    'px-2.5 py-0.5 [&_input[crisolInput]]:-mx-px [&_input[crisolInput]]:w-[calc(100%+2px)]';
  protected readonly form = inject(FormContext);
  private readonly editor = inject(RecordEditor);
  private readonly toastStore = inject(ToastStore);

  readonly model = input.required<string>();
  readonly arch = input.required<ArchElement>();
  readonly fields = input.required<FieldDescriptions>();
  readonly columns = input.required<ListColumn[]>();
  readonly record = input.required<ServerRecord | null>();
  readonly editing = input.required<ListEditing>();
  readonly leadingCell = input(false);
  readonly selected = input(false);
  readonly toggled = output<boolean>();
  readonly saved = output<number>();

  private readonly recordId = computed(() => this.record()?.id ?? null);

  constructor() {
    inject(FormSync).follow({
      model: this.model,
      fields: this.fields,
      arch: this.arch,
      recordId: this.recordId,
      record: this.record,
      newRecordContext: computed(() =>
        this.record() === null ? new ActionContext().withDefaults(this.editing().defaults()).values : null,
      ),
    });
    effect(() => {
      this.form.idPrefix.set(`line-${this.recordId()?.toString() ?? 'new'}-`);
    });
    effect(() => {
      const message = this.form.state.serverError();
      if (message) {
        untracked(() => {
          this.toastStore.show('danger', message);
        });
      }
    });
    effect(() => {
      const editing = this.editing();
      untracked(() => {
        editing.register(() => this.persist());
      });
    });
  }

  protected saveOnEnter(event: Event): void {
    event.preventDefault();
    void this.editing().leave();
  }

  private async persist(): Promise<boolean> {
    if (this.recordId() !== null && !this.form.state.dirty()) {
      return true;
    }
    const savedId = await this.editor.persist();
    if (savedId !== null) {
      this.saved.emit(savedId);
    }
    return savedId !== null;
  }
}
