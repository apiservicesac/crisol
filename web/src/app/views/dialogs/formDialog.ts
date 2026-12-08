import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ActionContext } from '../../core/actions/actionContext';
import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ModelApi } from '../../core/api/modelApi';
import { isRecordObject } from '../../core/api/narrow';
import { RecordApi } from '../../core/api/recordApi';
import type { ArchElement } from '../../core/api/types/viewArch';
import { evaluateExpression, evaluateModifier } from '../../core/arch/expressions/expressionEvaluator';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { FormContext } from '../form/host/formContext';
import { describeFormLayout, formFieldNames } from '../form/formLayout';
import { FormSkeleton } from '../form/formSkeleton';
import { FormNode } from '../form/nodes/formNode';
import { RecordEditor } from '../form/host/recordEditor';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { FormDialogRequest } from '../../core/actions/formDialogRequest';

/**
 * A form in a dialog, Odoo's `target: new` window actions (wizards, My Preferences): the sheet of the form view and
 * the buttons of its `<footer>`. An object button saves the record, calls its method and closes the dialog with what
 * the method answered, which `ActionService` follows; `special="cancel"` closes it. A one2many line opened from its
 * record shows the form its field writes, and saves or discards it.
 */
@Component({
  selector: 'crisol-form-dialog',
  imports: [Button, FormNode, FormSkeleton, Icon, TranslocoPipe],
  providers: [FormContext, RecordEditor],
  templateUrl: './formDialog.html',
  host: {
    class: 'flex max-h-[90vh] flex-col overflow-hidden rounded-xl bg-surface shadow-overlay',
    '[class]': 'widthClass',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormDialog {
  static readonly cancelSpecial = 'cancel';
  static readonly widths: Readonly<Record<string, string>> = {
    'extra-large': 'w-[min(96vw,1240px)]',
    large: 'w-[min(94vw,1000px)]',
  };
  static readonly defaultWidth = 'w-[min(94vw,760px)]';

  protected readonly request = inject<FormDialogRequest>(DIALOG_DATA);
  protected readonly widthClass = FormDialog.widthOf(new ActionContext(this.request.context).dialogSize());
  private readonly dialogRef = inject(DialogRef);
  protected readonly form = inject(FormContext);
  private readonly editor = inject(RecordEditor);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly errorReporter = inject(ErrorReporter);

  private readonly fieldsQuery = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.request.model),
    meta: { errorDisplay: 'inline' },
  }));
  private readonly viewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.request.model, 'form', this.request.viewXmlId),
    meta: { errorDisplay: 'inline' },
    enabled: !this.request.arch,
  }));
  private readonly arch = computed(() => this.request.arch ?? this.viewQuery.data()?.arch ?? null);
  private readonly fields = computed(() => this.fieldsQuery.data() ?? {});
  private readonly fieldNames = computed(() => formFieldNames(this.arch(), this.fields()));
  private readonly recordQuery = injectQuery(() => ({
    ...this.recordApi.readQuery(this.request.model, [this.request.resId ?? 0], this.fieldNames()),
    meta: { errorDisplay: 'inline' },
    enabled: this.request.resId !== null && this.fieldNames().length > 0,
  }));

  protected readonly title = computed(() => this.request.title || this.arch()?.attrs['string'] || '');
  protected readonly sheetNodes = computed(() => describeFormLayout(this.arch()).sheetNodes);
  protected readonly footerButtons = computed(() => {
    const arch = this.arch();
    return arch ? FormDialog.footerButtons(arch) : [];
  });
  /** A one2many line without buttons of its own gets Save & Close and Discard. */
  protected readonly savesRecord = computed(
    () => this.request.recordDialog === true && this.footerButtons().length === 0,
  );
  protected readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      (!this.request.arch && this.viewQuery.isPending()) ||
      (this.request.resId !== null && this.recordQuery.isPending()),
  );
  protected readonly setupError = computed(
    () => this.fieldsQuery.error() ?? this.viewQuery.error() ?? this.recordQuery.error(),
  );

  constructor() {
    effect(() => {
      this.form.model.set(this.request.model);
      this.form.fields.set(this.fields());
      this.form.arch.set(this.arch());
      this.form.recordId.set(this.request.resId);
    });
    effect(() => {
      const record = this.recordQuery.data()?.[0] ?? null;
      untracked(() => {
        this.form.state.record.set(record);
      });
    });
    effect(() => {
      const ready = this.fieldsQuery.isSuccess();
      if (ready && this.request.resId === null) {
        untracked(() => void this.form.startNewRecord(this.request.context));
      }
    });
    this.form.runObjectButton = (methodName, methodArguments) => this.runMethod(methodName, methodArguments ?? {});
  }

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }

  protected visible(button: ArchElement): boolean {
    return !evaluateModifier(button.attrs['invisible'], this.form.state.values());
  }

  protected highlighted(button: ArchElement): boolean {
    return new ArchElementReader(button).isHighlighted();
  }

  protected async press(button: ArchElement): Promise<void> {
    if (button.attrs['special'] === FormDialog.cancelSpecial) {
      this.dialogRef.close(null);
      return;
    }
    const methodName = button.attrs['name'];
    if (button.attrs['type'] === 'object' && methodName) {
      const context = evaluateExpression(button.attrs['context'], this.form.state.values());
      await this.runMethod(methodName, isRecordObject(context) ? context : {});
    }
  }

  /** Save & Close: saves the line and closes with `true`. */
  protected async saveAndClose(): Promise<void> {
    if ((await this.editor.persist()) !== null) {
      this.dialogRef.close(true);
    }
  }

  private async runMethod(methodName: string, methodArguments: object): Promise<void> {
    const outcome = await this.editor.callMethod(methodName, methodArguments);
    if (outcome !== null) {
      this.dialogRef.close(outcome.result ?? null);
    }
  }

  private static footerButtons(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'footer'
        ? ArchElementReader.children(child).filter((button) => button.tag === 'button')
        : FormDialog.footerButtons(child),
    );
  }

  private static widthOf(size: string | null): string {
    return (size === null ? undefined : FormDialog.widths[size]) ?? FormDialog.defaultWidth;
  }
}
