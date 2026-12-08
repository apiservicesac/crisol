import { DOCUMENT } from '@angular/common';
import { DestroyRef, InjectionToken, Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { Confirmation } from '../../../design/confirmDialog/confirmation';
import { FormContext } from './formContext';

/**
 * Leaving a form with unsaved changes, the same in every host (form, settings): asks first and drops the changes
 * when the user leaves, and has the browser ask before the tab closes. The settings ask their own question
 * (`messageKey`).
 */
@Injectable()
export class UnsavedChanges {
  /** The translation key of the question. */
  static readonly messageKey = new InjectionToken<string>('UnsavedChanges.messageKey', {
    factory: () => 'form.unsavedMessage',
  });

  private readonly form = inject(FormContext);
  private readonly confirmation = inject(Confirmation);
  private readonly transloco = inject(TranslocoService);
  private readonly question = inject(UnsavedChanges.messageKey);

  constructor() {
    const window = inject(DOCUMENT).defaultView;
    const warn = (event: BeforeUnloadEvent): void => {
      this.warnBeforeUnload(event);
    };
    window?.addEventListener('beforeunload', warn);
    inject(DestroyRef).onDestroy(() => {
      window?.removeEventListener('beforeunload', warn);
    });
  }

  async canLeave(): Promise<boolean> {
    if (!this.form.state.dirty()) {
      return true;
    }
    const leave = await this.confirmation.ask({
      title: this.transloco.translate('form.unsavedTitle'),
      message: this.transloco.translate(this.question),
      confirmLabel: this.transloco.translate('form.leaveWithoutSaving'),
      cancelLabel: this.transloco.translate('form.stay'),
      danger: true,
    });
    if (leave) {
      this.form.state.discard();
    }
    return leave;
  }

  /** The browser's own question when the tab closes or reloads with changes. */
  private warnBeforeUnload(event: BeforeUnloadEvent): void {
    if (this.form.state.dirty()) {
      event.preventDefault();
    }
  }
}
