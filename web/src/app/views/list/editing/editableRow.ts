import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, untracked } from '@angular/core';
import { FormSync } from '../../form/host/formSync';
import { ActionContext } from '../../../core/actions/actionContext';
import { TranslocoPipe } from '@jsverse/transloco';
import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { IconButton } from '../../../design/iconButton/iconButton';
import { ToastStore } from '../../../core/feedback/toastStore';
import { FormContext } from '../../form/host/formContext';
import { FieldNode } from '../../form/nodes/fieldNode';
import { RecordEditor } from '../../form/host/recordEditor';
import type { ListColumn } from '../listColumn';
import type { ListEditing } from './listEditing';

/**
 * The row of an editable list being edited in place, as Odoo's: each column's field widget over one record (or a
 * new line with the list's defaults), saved with Enter, the check button or by moving to another row, and dropped
 * with Escape or the cross. It reuses the form's context and editor, so widgets, onchange and validation behave as in
 * a form.
 */
@Component({
  selector: 'tr[crisol-editable-row]',
  imports: [Checkbox, FieldNode, IconButton, TranslocoPipe],
  providers: [FormContext, FormSync, RecordEditor],
  template: `
    @if (leadingCell()) {
      <td class="h-10 w-11 border-b border-line pl-3.5">
        @if (record() !== null) {
          <crisol-checkbox [checked]="selected()" (checkedChange)="toggled.emit($event)" />
        }
      </td>
    }
    @for (column of columns(); track column.name) {
      <td class="border-b border-line px-2.5 py-0.5 align-middle">
        <crisol-field-node [node]="column.node" display="cell" />
      </td>
    }
    <td class="border-b border-line px-1 text-right whitespace-nowrap">
      <button
        crisol-icon-button
        type="button"
        icon="check"
        variant="accent"
        size="sm"
        [label]="'list.saveLine' | transloco"
        [disabled]="form.busy()"
        (click)="save()"
      ></button>
      <button
        crisol-icon-button
        type="button"
        icon="close"
        variant="muted"
        size="sm"
        [label]="'list.discardLine' | transloco"
        [disabled]="form.busy()"
        (click)="editing().close()"
      ></button>
    </td>
  `,
  host: {
    class: 'bg-accent-soft/40',
    '(keydown.enter)': 'saveOnEnter($event)',
    '(keydown.escape)': 'editing().close()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class EditableRow {
  protected readonly form = inject(FormContext);
  private readonly editor = inject(RecordEditor);
  private readonly toastStore = inject(ToastStore);

  readonly model = input.required<string>();
  readonly arch = input.required<ArchElement>();
  readonly fields = input.required<FieldDescriptions>();
  readonly columns = input.required<ListColumn[]>();
  /** The record edited; null for the new line. */
  readonly record = input.required<ServerRecord | null>();
  readonly editing = input.required<ListEditing>();
  /** A first cell under the selection column of the list, with the record's checkbox (none on a new line). */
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

  protected async save(): Promise<void> {
    if (await this.persist()) {
      this.editing().close();
    }
  }

  protected saveOnEnter(event: Event): void {
    event.preventDefault();
    void this.save();
  }

  /** Saves the line when it changed (a new line always); resolves to whether it is saved. */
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
