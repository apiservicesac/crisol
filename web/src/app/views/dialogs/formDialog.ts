import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { FormLoader } from '../form/host/formLoader';
import { FormSync } from '../form/host/formSync';
import { FormButtonHost } from '../form/host/formButtonHost';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { ActionContext } from '../../core/actions/actionContext';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { FormContext } from '../form/host/formContext';
import { FormLayoutReader } from '../form/formLayoutReader';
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
  providers: [FormContext, FormLoader, FormSync, RecordEditor, { provide: ArchButtonHost, useClass: FormButtonHost }],
  templateUrl: './formDialog.html',
  host: {
    class: 'flex max-h-[90vh] flex-col overflow-hidden rounded-xl bg-surface shadow-overlay',
    '[class]': 'widthClass',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormDialog {
  static readonly widths: Readonly<Record<string, string>> = {
    'extra-large': 'w-[min(96vw,1240px)]',
    large: 'w-[min(94vw,1000px)]',
  };
  static readonly defaultWidth = 'w-[min(94vw,760px)]';

  protected readonly request = inject<FormDialogRequest>(DIALOG_DATA);
  protected readonly widthClass = FormDialog.widthOf(new ActionContext(this.request.context).dialogSize());
  private readonly dialogRef = inject(DialogRef);
  protected readonly form = inject(FormContext);
  private readonly loader = inject(FormLoader);
  private readonly editor = inject(RecordEditor);
  private readonly runner = inject(ArchButtonRunner);
  private readonly host = inject(ArchButtonHost);
  private readonly errorReporter = inject(ErrorReporter);

  private readonly arch = computed(() => this.loader.arch());

  protected readonly title = computed(() => this.request.title || this.arch()?.attrs['string'] || '');
  protected readonly sheetNodes = computed(() => FormLayoutReader.describeFormLayout(this.arch()).sheetNodes);
  protected readonly footerButtons = computed(() => {
    const arch = this.arch();
    return arch ? FormDialog.footerButtons(arch) : [];
  });
  /** A one2many line without buttons of its own gets Save & Close and Discard. */
  protected readonly savesRecord = computed(
    () => this.request.recordDialog === true && this.footerButtons().length === 0,
  );
  protected readonly loading = computed(() => this.loader.loading());
  protected readonly setupError = computed(() => this.loader.setupError());

  constructor() {
    const model = signal(this.request.model);
    const recordId = signal(this.request.resId);
    this.loader.load({
      model,
      recordId,
      viewXmlId: signal(this.request.viewXmlId),
      inlineArch: signal(this.request.arch ?? null),
    });
    inject(FormSync).follow({
      model,
      fields: this.loader.fields,
      arch: this.arch,
      recordId,
      record: this.loader.record,
      newRecordContext: computed(() =>
        this.loader.ready() && this.request.resId === null ? this.request.context : null,
      ),
    });
  }

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }

  protected visible(button: ArchElement): boolean {
    return !ExpressionEvaluator.evaluateModifier(button.attrs['invisible'], this.form.state.values());
  }

  protected highlighted(button: ArchElement): boolean {
    return new ArchElementReader(button).isHighlighted();
  }

  protected async press(button: ArchElement): Promise<void> {
    await this.runner.run(button, this.form.state.values(), this.host);
  }

  protected close(): void {
    this.dialogRef.close(null);
  }

  /** Save & Close: saves the line and closes with `true`. */
  protected async saveAndClose(): Promise<void> {
    if ((await this.editor.persist()) !== null) {
      this.dialogRef.close(true);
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
