import { computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { ActionService } from '../../core/actions/actionService';
import { ServerActionApi } from '../../core/api/serverActionApi';
import type { ServerActionChoice } from '../../core/api/types/serverActionChoice';
import { RecordMutations } from '../../core/data/recordMutations';
import { ErrorReporter } from '../../core/feedback/errorReporter';

export class ServerActionChoices {
  private static readonly valuePrefix = 'server:';
  static readonly value = (action: ServerActionChoice): string => `${ServerActionChoices.valuePrefix}${action.id}`;
  private readonly serverActionApi = inject(ServerActionApi);
  private readonly mutations = inject(RecordMutations);
  private readonly actionService = inject(ActionService);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly query;

  readonly actions;

  constructor(
    private readonly model: () => string,
    private readonly ids: () => readonly number[],
    private readonly viewType: () => string,
  ) {
    this.query = injectQuery(() => ({
      ...this.serverActionApi.serverActionsQuery(this.model(), this.viewType()),
      enabled: this.model() !== '',
    }));
    this.actions = computed<ServerActionChoice[]>(() => (this.ids().length > 0 ? (this.query.data() ?? []) : []));
  }

  run(value: string): boolean {
    const action = this.actions().find((candidate) => ServerActionChoices.value(candidate) === value);
    if (action) {
      void this.execute(action);
    }
    return action !== undefined;
  }

  private async execute(action: ServerActionChoice): Promise<void> {
    const model = this.model();
    try {
      const result = await this.mutations.call(ServerActionApi.model, 'run', [action.id], {
        active_model: model,
        active_ids: [...this.ids()],
      });
      await this.mutations.refresh(model);
      await this.actionService.run(result);
    } catch (error) {
      this.errorReporter.report(error);
    }
  }
}
