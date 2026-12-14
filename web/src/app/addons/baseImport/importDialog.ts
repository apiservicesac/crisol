import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ModelApi } from '../../core/api/modelApi';
import { RecordMutations } from '../../core/data/recordMutations';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ToastStore } from '../../core/feedback/toastStore';
import { PluralKey } from '../../core/i18n/pluralKey';
import { Button } from '../../design/button/button';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Dialog } from '../../design/dialog/dialog';
import { ImportApi, type ImportOptions } from './importApi';
import type { ImportMessage, ImportPreview } from './importPreview';

export interface ImportRequest {
  model: string;
}

@Component({
  selector: 'crisol-import-dialog',
  imports: [Button, Checkbox, Dialog, TranslocoPipe],
  templateUrl: './importDialog.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ImportDialog {
  static readonly separators: readonly { value: string; label: string }[] = [
    { value: ',', label: 'import.comma' },
    { value: ';', label: 'import.semicolon' },
    { value: '\t', label: 'import.tab' },
    { value: '|', label: 'import.pipe' },
  ];
  static readonly sampleRows = 3;

  private readonly importApi = inject(ImportApi);
  private readonly modelApi = inject(ModelApi);
  private readonly mutations = inject(RecordMutations);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  protected readonly dialogRef = inject<DialogRef<boolean>>(DialogRef);
  protected readonly request = inject<ImportRequest>(DIALOG_DATA);

  protected readonly separators = ImportDialog.separators;
  protected readonly fileName = signal<string | null>(null);
  protected readonly attachmentId = signal<number | null>(null);
  protected readonly separator = signal(',');
  protected readonly hasHeaders = signal(true);
  protected readonly preview = signal<ImportPreview | null>(null);
  protected readonly columns = signal<(string | null)[]>([]);
  protected readonly messages = signal<ImportMessage[]>([]);
  protected readonly tested = signal(false);
  protected readonly busy = signal(false);

  private readonly fields = injectQuery(() => this.modelApi.fieldsQuery(this.request.model));
  protected readonly choices = computed(() => {
    const described = this.fields.data() ?? {};
    return (this.preview()?.fields ?? [])
      .map((name) => ({ name, label: described[name]?.string ?? name }))
      .sort((left, right) => left.label.localeCompare(right.label));
  });
  protected readonly samples = computed(() => {
    const preview = this.preview();
    if (!preview) {
      return [];
    }
    return preview.matches.map((_, column) =>
      preview.preview
        .slice(0, ImportDialog.sampleRows)
        .map((row) => row[column] ?? '')
        .filter((cell) => cell !== '')
        .join(' · '),
    );
  });

  protected async choose(input: HTMLInputElement): Promise<void> {
    const file = input.files?.[0];
    input.value = '';
    if (!file) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      this.fileName.set(file.name);
      this.attachmentId.set(await this.importApi.upload(file));
      await this.load();
    }, this.busy);
  }

  protected async changeSeparator(value: string): Promise<void> {
    this.separator.set(value);
    await this.errorReporter.attempt(() => this.load(), this.busy);
  }

  protected async changeHeaders(value: boolean): Promise<void> {
    this.hasHeaders.set(value);
    await this.errorReporter.attempt(() => this.load(), this.busy);
  }

  protected assign(column: number, field: string): void {
    this.columns.update((current) => current.map((value, index) => (index === column ? field || null : value)));
    this.tested.set(false);
    this.messages.set([]);
  }

  protected async test(): Promise<void> {
    await this.errorReporter.attempt(async () => {
      const result = await this.execute(true);
      this.messages.set(result.messages);
      this.tested.set(true);
    }, this.busy);
  }

  protected async import(): Promise<void> {
    await this.errorReporter.attempt(async () => {
      const result = await this.execute(false);
      if (result.messages.length > 0) {
        this.messages.set(result.messages);
        this.tested.set(true);
        return;
      }
      const count = result.ids.length;
      this.toastStore.show('success', this.transloco.translate(PluralKey.pluralKey('import.done', count), { count }));
      await this.mutations.refresh(this.request.model);
      this.dialogRef.close(true);
    }, this.busy);
  }

  protected columnLabel(column: number): string {
    const header = this.preview()?.headers[column];
    return header || this.transloco.translate('import.column', { number: column + 1 });
  }

  private async load(): Promise<void> {
    const attachmentId = this.attachmentId();
    if (attachmentId === null) {
      return;
    }
    const preview = await this.importApi.preview(this.request.model, attachmentId, this.options());
    this.preview.set(preview);
    this.columns.set(preview.matches);
    this.messages.set([]);
    this.tested.set(false);
  }

  private execute(dryrun: boolean) {
    return this.importApi.run(this.request.model, this.attachmentId() ?? 0, this.options(), this.columns(), dryrun);
  }

  private options(): ImportOptions {
    return { separator: this.separator(), has_headers: this.hasHeaders() };
  }
}
