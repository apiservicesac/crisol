import { Injectable, inject } from '@angular/core';
import { ActionContext } from './actionContext';
import { Router } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query';
import { ServerJson } from '../api/serverJson';
import type { WindowAction } from '../api/types/menuItem';
import type { ClientActionResult, MethodAction, WindowActionResult } from '../api/types/methodAction';
import { MethodActionType } from '../api/types/methodActionType';
import { SimulationStore } from '../session/simulationStore';
import { ToastStore } from '../feedback/toastStore';
import { FormDialogOpener } from './formDialogOpener';
import type { FormDialogRequest } from './formDialogRequest';
import type { ArchButtonHost } from './archButtonHost';
import { ActionResolver } from '../router/actionResolver';
import { ActionStack } from '../router/actionStack';
import { CrisolUrl } from '../router/crisolUrl';
import { UrlOpener } from './urlOpener';
import { ClientActionOpener } from './clientActionOpener';

@Injectable({ providedIn: 'root' })
export class ActionService {
  static readonly reloadTag = 'reload';
  static readonly seeAsUserTag = 'see_as_user';
  static readonly notificationTag = 'display_notification';
  static readonly dialogTarget = 'new';

  private readonly formDialog = inject(FormDialogOpener);
  private readonly simulation = inject(SimulationStore);
  private readonly queryClient = inject(QueryClient);
  private readonly router = inject(Router);
  private readonly toastStore = inject(ToastStore);
  private readonly resolver = inject(ActionResolver);
  private readonly actionStack = inject(ActionStack);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly urlOpener = inject(UrlOpener);
  private readonly clientActions = inject(ClientActionOpener, { optional: true });

  async run(result: unknown, host: ArchButtonHost | null = null, keepOnNavigation = false): Promise<void> {
    if (!ServerJson.isRecordObject(result)) {
      return;
    }
    const action = ServerJson.trustServerJson<MethodAction>(result);
    if (action.type === MethodActionType.client) {
      await this.runClientAction(action);
    } else if (action.type === MethodActionType.url) {
      this.urlOpener.open(action.url, action.target ?? 'new');
    } else if (action.type === MethodActionType.window) {
      const resId = typeof action.res_id === 'number' ? action.res_id : null;
      if (action.target === ActionService.dialogTarget) {
        await this.run(await this.openDialog(action, resId, keepOnNavigation), host, keepOnNavigation);
      } else if (host) {
        await this.openAbove(host, this.resolver.byModel(action.res_model), resId);
      }
    }
  }

  async openWindowAction(
    action: WindowAction,
    host: ArchButtonHost | null,
    activeId: number | null = null,
  ): Promise<void> {
    if (action.target === ActionService.dialogTarget || !host) {
      await this.openAction(action, activeId);
    } else {
      await this.openAbove(host, action, null);
    }
  }

  async openAction(action: WindowAction, active: number | readonly number[] | null = null): Promise<void> {
    const activeIds = active === null ? [] : typeof active === 'number' ? [active] : active;
    const context = new ActionContext(action.context).withActiveIds(activeIds).values;
    await this.run(
      {
        type: MethodActionType.window,
        res_model: action.model,
        name: action.name,
        target: ActionService.dialogTarget,
        context,
        views: [[false, 'form']],
      },
      null,
      true,
    );
  }

  private async openAbove(host: ArchButtonHost, action: WindowAction | null, resId: number | null): Promise<void> {
    const trail = host.trail();
    if (action && trail && (await host.canLeave())) {
      await this.router.navigateByUrl(
        this.crisolUrl.serialize(this.actionStack.withOpenedAction(trail, action.path, resId)),
      );
    }
  }

  private async runClientAction(action: ClientActionResult): Promise<void> {
    if (action.tag === ActionService.reloadTag) {
      window.location.reload();
    } else if (action.tag === ActionService.notificationTag) {
      const message = action.params?.['message'];
      const danger = action.params?.['type'] === 'danger' || action.params?.['type'] === 'warning';
      if (typeof message === 'string') {
        this.toastStore.show(danger ? 'danger' : 'success', message);
      }
    } else if (action.tag === ActionService.seeAsUserTag) {
      const userId = action.params?.['user_id'];
      const name = action.params?.['name'];
      if (typeof userId === 'number') {
        this.simulation.start({ id: userId, name: typeof name === 'string' ? name : `#${userId}` });
        this.queryClient.clear();
        await this.router.navigateByUrl('/crisol');
      }
    } else if (this.clientActions) {
      await this.clientActions.open(action.tag, action.params ?? {});
    }
  }

  private async openDialog(
    action: WindowActionResult,
    resId: number | null,
    keepOnNavigation: boolean,
  ): Promise<unknown> {
    const formView = action.views?.find(([, viewType]) => viewType === 'form')?.[0];
    const request: FormDialogRequest = {
      model: action.res_model,
      resId,
      title: action.name ?? '',
      context: action.context ?? {},
      viewXmlId: typeof formView === 'string' ? formView : null,
    };
    return this.openFormDialog(request, keepOnNavigation);
  }

  openFormDialog(request: FormDialogRequest, keepOnNavigation = false): Promise<unknown> {
    return this.formDialog.open(request, keepOnNavigation);
  }
}
