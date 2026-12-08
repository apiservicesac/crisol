import type { RecordMutations } from '../data/recordMutations';
import type { ResolvedStackEntry } from '../router/resolvedStackEntry';
import { ArchButtonHost } from './archButtonHost';
import type { MethodOutcome } from './methodOutcome';

/** The buttons of a stored record outside a form: a kanban card, a line of a one2many. */
export class RecordButtonHost extends ArchButtonHost {
  constructor(
    private readonly mutations: RecordMutations,
    private readonly model: () => string,
    private readonly recordId: () => number,
    private readonly stack: () => readonly ResolvedStackEntry[] | null,
    private readonly open: () => void = () => undefined,
  ) {
    super();
  }

  trail(): readonly ResolvedStackEntry[] | null {
    return this.stack();
  }

  async callMethod(methodName: string, methodArguments: object): Promise<MethodOutcome> {
    const recordId = this.recordId();
    const result = await this.mutations.call(this.model(), methodName, [recordId], methodArguments);
    return { recordId, result };
  }

  close(): boolean {
    return false;
  }

  override openRecord(): void {
    this.open();
  }
}
