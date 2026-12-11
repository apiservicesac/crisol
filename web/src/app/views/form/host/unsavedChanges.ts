import { DOCUMENT } from '@angular/common';
import { DestroyRef, InjectionToken, Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { Confirmation } from '../../../design/confirmDialog/confirmation';
import { FormContext } from './formContext';

@Injectable()
export class UnsavedChanges {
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

  private warnBeforeUnload(event: BeforeUnloadEvent): void {
    if (this.form.state.dirty()) {
      event.preventDefault();
    }
  }
}
