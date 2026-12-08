import type { ResolvedStackEntry } from '../router/resolvedStackEntry';
import type { MethodOutcome } from './methodOutcome';

/**
 * Where an arch button runs (a form, a dialog, a kanban card, a line of a one2many, the settings): how its method
 * runs on the record, where the window actions it answers open, and what closing means. `ArchButtonRunner` does the
 * rest the same way for all of them.
 */
export abstract class ArchButtonHost {
  /** The breadcrumb stack window actions open above; null opens none there (a dialog closes with them instead). */
  abstract trail(): readonly ResolvedStackEntry[] | null;

  /** Calls a method on the host's record (a form saves it first); null when it could not run. */
  abstract callMethod(methodName: string, methodArguments: object): Promise<MethodOutcome | null>;

  /** A dialog closes with what its button answered, or with nothing on `special="cancel"`; false elsewhere. */
  abstract close(result: unknown): boolean;

  /** Before leaving for another action: the settings ask about unsaved changes. */
  canLeave(): Promise<boolean> {
    return Promise.resolve(true);
  }

  /** `<a type="open">` of a kanban card (Module Info). */
  openRecord(): void {
    // Only cards open their record.
  }
}
