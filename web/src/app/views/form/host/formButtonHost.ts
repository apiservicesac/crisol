import { DialogRef } from '@angular/cdk/dialog';
import { Injectable, inject } from '@angular/core';
import { ArchButtonHost } from '../../../core/actions/archButtonHost';
import type { MethodOutcome } from '../../../core/actions/methodOutcome';
import type { ResolvedStackEntry } from '../../../core/router/resolvedStackEntry';
import { ScreenTrail } from '../../../core/router/screenTrail';
import { RecordEditor } from './recordEditor';

@Injectable()
export class FormButtonHost extends ArchButtonHost {
  private readonly editor = inject(RecordEditor);
  private readonly screenTrail = inject(ScreenTrail);
  private readonly dialogRef = inject(DialogRef, { optional: true });

  trail(): readonly ResolvedStackEntry[] | null {
    return this.dialogRef ? null : this.screenTrail.entries();
  }

  callMethod(methodName: string, methodArguments: object): Promise<MethodOutcome | null> {
    return this.editor.callMethod(methodName, methodArguments);
  }

  close(result: unknown): boolean {
    if (!this.dialogRef) {
      return false;
    }
    this.dialogRef.close(result);
    return true;
  }
}
