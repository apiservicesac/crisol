import { Injectable, inject } from '@angular/core';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import type { MethodOutcome } from '../../core/actions/methodOutcome';
import { RecordMutations } from '../../core/data/recordMutations';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ScreenTrail } from '../../core/router/screenTrail';
import { FormContext } from '../form/host/formContext';
import { UnsavedChanges } from '../form/host/unsavedChanges';

/** The buttons of the settings: a method runs on the settings record, and leaving asks about unsaved changes first. */
@Injectable()
export class SettingsButtonHost extends ArchButtonHost {
  private readonly form = inject(FormContext);
  private readonly mutations = inject(RecordMutations);
  private readonly screenTrail = inject(ScreenTrail);
  private readonly unsavedChanges = inject(UnsavedChanges);

  trail(): readonly ResolvedStackEntry[] | null {
    return this.screenTrail.entries();
  }

  async callMethod(methodName: string, methodArguments: object): Promise<MethodOutcome | null> {
    const recordId = this.form.recordId();
    if (recordId === null || !(await this.unsavedChanges.canLeave())) {
      return null;
    }
    const result = await this.mutations.call(this.form.model(), methodName, [recordId], methodArguments);
    return { recordId, result };
  }

  close(): boolean {
    return false;
  }

  override canLeave(): Promise<boolean> {
    return this.unsavedChanges.canLeave();
  }
}
