import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { QueryClient } from '@tanstack/angular-query';
import { ApiError } from '../../../core/api/apiError';
import { ErrorDescriber } from '../../../core/api/errorDescriber';
import { RecordApi } from '../../../core/api/recordApi';
import { Confirmation } from '../../../design/confirmDialog/confirmation';
import { ToastStore } from '../../../core/feedback/toastStore';
import { FormContext } from './formContext';
import type { MethodOutcome } from './methodOutcome';

/** Writes of one form: save, object buttons, archive and delete. Each refreshes the model's cached queries. */
@Injectable()
export class RecordEditor {
  private readonly form = inject(FormContext);
  private readonly recordApi = inject(RecordApi);
  private readonly queryClient = inject(QueryClient);
  private readonly toastStore = inject(ToastStore);
  private readonly confirmation = inject(Confirmation);
  private readonly errorDescriber = inject(ErrorDescriber);
  private readonly transloco = inject(TranslocoService);

  /** Saves when needed and resolves to the record id, or null when nothing could be saved. */
  async persist(): Promise<number | null> {
    const arch = this.form.arch();
    if (!arch) {
      return null;
    }
    const missing = this.form.state.missingRequiredFields(arch, this.form.fields());
    if (missing.length > 0) {
      this.form.state.validationRequested.set(true);
      this.form.invalidFieldNames.set(new Set(missing));
      return null;
    }
    const recordId = this.form.recordId();
    if (recordId !== null && !this.form.state.dirty()) {
      return recordId;
    }
    return this.run(async () => {
      const fields = this.form.fields();
      const savedId =
        recordId ?? (await this.recordApi.create(this.form.model(), this.form.state.serializedCreation(fields)));
      if (recordId !== null) {
        await this.recordApi.write(this.form.model(), [recordId], this.form.state.serializedChanges(fields));
      }
      await this.refresh();
      this.form.state.discard();
      this.form.invalidFieldNames.set(new Set());
      return savedId;
    });
  }

  /**
   * Saves first (a method runs on a stored record), then calls it with the arguments. Resolves to the record id and
   * what the method answered, or null when it could not run.
   */
  async callMethod(methodName: string, methodArguments: object = {}): Promise<MethodOutcome | null> {
    const savedId = await this.persist();
    if (savedId === null) {
      return null;
    }
    return this.run(async () => {
      const result = await this.recordApi.call(this.form.model(), methodName, [savedId], methodArguments);
      await this.refresh();
      return { recordId: savedId, result };
    });
  }

  async setActive(recordId: number, active: boolean): Promise<void> {
    const done = await this.run(async () => {
      await this.recordApi.write(this.form.model(), [recordId], { active });
      await this.refresh();
      return true;
    });
    if (done) {
      this.toastStore.show('success', this.transloco.translate(active ? 'form.unarchived' : 'form.archived'));
    }
  }

  /** Asks, then deletes. Resolves to whether the record is gone. */
  async delete(recordId: number, recordName: string): Promise<boolean> {
    const confirmed = await this.confirmation.ask({
      title: this.transloco.translate('form.deleteTitle'),
      message: this.transloco.translate('form.deleteMessage', { name: recordName }),
      confirmLabel: this.transloco.translate('actions.delete'),
      cancelLabel: this.transloco.translate('common.cancel'),
      danger: true,
    });
    if (!confirmed) {
      return false;
    }
    const deleted = await this.run(async () => {
      await this.recordApi.unlink(this.form.model(), [recordId]);
      // Only mark stale: refetching now would read the deleted record; lists refetch when they mount.
      await this.queryClient.invalidateQueries({
        queryKey: RecordApi.modelKey(this.form.model()),
        refetchType: 'none',
      });
      return true;
    });
    if (deleted) {
      this.toastStore.show('success', this.transloco.translate('form.deleted'));
    }
    return deleted === true;
  }

  private refresh(): Promise<void> {
    return this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.form.model()) });
  }

  private async run<Result>(operation: () => Promise<Result>): Promise<Result | null> {
    this.form.busy.set(true);
    try {
      return await operation();
    } catch (error) {
      this.reportError(error);
      return null;
    } finally {
      this.form.busy.set(false);
    }
  }

  /** 422 and 400 stay on the form as an inline alert; anything else is a toast. 401 already redirected. */
  private reportError(error: unknown): void {
    if (error instanceof ApiError && error.isUnauthorized) {
      return;
    }
    if (error instanceof ApiError && error.isValidation) {
      this.form.state.serverError.set(this.errorDescriber.describe(error));
    } else {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }
}
