import type { ResolvedStackEntry } from '../router/resolvedStackEntry';
import type { MethodOutcome } from './methodOutcome';

export abstract class ArchButtonHost {
  abstract trail(): readonly ResolvedStackEntry[] | null;

  abstract callMethod(methodName: string, methodArguments: object): Promise<MethodOutcome | null>;

  abstract close(result: unknown): boolean;

  canLeave(): Promise<boolean> {
    return Promise.resolve(true);
  }

  openRecord(): void {
    // Only kanban cards open their record.
  }
}
