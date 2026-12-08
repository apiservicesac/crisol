import { Injectable, inject } from '@angular/core';
import type { RecordValues } from '../api/types/recordValues';
import type { ArchElement } from '../api/types/viewArch';
import { ArchElementReader } from '../arch/archElementReader';
import { ExpressionEvaluator } from '../arch/expressions/expressionEvaluator';
import { ErrorReporter } from '../feedback/errorReporter';
import { ActionResolver } from '../router/actionResolver';
import { ActionContext } from './actionContext';
import type { ArchButtonHost } from './archButtonHost';
import type { MethodOutcome } from './methodOutcome';
import { ActionService } from './actionService';

/**
 * Runs a button of an arch wherever it is (form header and sheet, dialog footer, kanban card, one2many line,
 * settings), as Odoo: `special="cancel"` closes the dialog, `type="object"` calls the method with the button's
 * evaluated `context` and follows the action it answers, `type="action"` opens the window action the server put in
 * `name`, `type="open"` opens the card's record.
 */
@Injectable({ providedIn: 'root' })
export class ArchButtonRunner {
  static readonly cancelSpecial = 'cancel';

  private readonly actions = inject(ActionService);
  private readonly resolver = inject(ActionResolver);
  private readonly errorReporter = inject(ErrorReporter);

  async run(button: ArchElement, values: RecordValues, host: ArchButtonHost): Promise<void> {
    const reader = new ArchElementReader(button);
    const name = reader.attribute('name') ?? '';
    if (reader.attribute('special') === ArchButtonRunner.cancelSpecial) {
      host.close(null);
      return;
    }
    switch (reader.attribute('type')) {
      case 'open':
        host.openRecord();
        break;
      case 'object':
        if (name) {
          await this.runObject(
            name,
            ActionContext.of(ExpressionEvaluator.evaluateExpression(reader.attribute('context'), values)).values,
            host,
          );
        }
        break;
      case 'action':
        await this.openAction(Number(name), host);
        break;
    }
  }

  /** Calls a method on the host's record and follows what it answers, as an object button. */
  async runObject(methodName: string, methodArguments: object, host: ArchButtonHost): Promise<void> {
    let outcome: MethodOutcome | null;
    try {
      outcome = await host.callMethod(methodName, methodArguments);
    } catch (error) {
      this.errorReporter.report(error);
      return;
    }
    if (outcome !== null && !host.close(outcome.result ?? null)) {
      await this.errorReporter.attempt(() => this.actions.run(outcome.result, host));
    }
  }

  private async openAction(actionId: number, host: ArchButtonHost): Promise<void> {
    const action = Number.isInteger(actionId) ? this.resolver.byId(actionId) : null;
    if (action) {
      await this.actions.openWindowAction(action, host);
    }
  }
}
