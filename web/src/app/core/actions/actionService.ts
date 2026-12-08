import { Injectable, inject } from '@angular/core';
import { ActionContext } from './actionContext';
import { Router } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query';
import { ServerJson } from '../api/serverJson';
import type { WindowAction } from '../api/types/menuItem';
import type { ClientActionResult, MethodAction, WindowActionResult } from '../api/types/methodAction';
import { SimulationStore } from '../session/simulationStore';
import { ToastStore } from '../feedback/toastStore';
import { FormDialogOpener } from './formDialogOpener';
import type { FormDialogRequest } from './formDialogRequest';
import type { ArchButtonHost } from './archButtonHost';
import { ActionResolver } from '../router/actionResolver';
import { ActionStack } from '../router/actionStack';
import { CrisolUrl } from '../router/crisolUrl';

/**
 * Follows what a method answered, as Odoo's action service: `reload` reloads the page, `display_notification` shows
 * its message as a toast, `see_as_user` shows the application as another user, a window action with `target: new`
 * opens its form in a dialog (and follows what that dialog's buttons answer), any other window action opens above
 * the screen of the button that ran it (its host's breadcrumbs).
 */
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

  async run(result: unknown, host: ArchButtonHost | null = null, keepOnNavigation = false): Promise<void> {
    if (!ServerJson.isRecordObject(result)) {
      return;
    }
    const action = ServerJson.trustServerJson<MethodAction>(result);
    if (action.type === 'ir.actions.client') {
      await this.runClientAction(action);
    } else if (action.type === 'ir.actions.act_window') {
      const resId = typeof action.res_id === 'number' ? action.res_id : null;
      if (action.target === ActionService.dialogTarget) {
        await this.run(await this.openDialog(action, resId, keepOnNavigation), host, keepOnNavigation);
      } else if (host) {
        await this.openAbove(host, this.resolver.byModel(action.res_model), resId);
      }
    }
  }

  /**
   * A window action of the menus or of a form's gear that opens in a dialog: its form on a new record, which gets the
   * record it was opened from in the field its context names (`active_id_field`). The dialog stays while the page
   * behind it changes.
   */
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

  /** A window action of the menus or of a form's gear that opens in a dialog. */
  async openAction(action: WindowAction, activeId: number | null = null): Promise<void> {
    const context = new ActionContext(action.context).withActiveId(activeId).values;
    await this.run(
      {
        type: 'ir.actions.act_window',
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

  /** Opens an action (one of its records) above the host's screen in the breadcrumbs, once the host may be left. */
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
    }
  }

  /** Resolves to what the dialog's button answered, null when it was closed. */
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

  /** Opens a form in a dialog (a one2many line, a wizard); resolves to what it closed with, null when dismissed. */
  openFormDialog(request: FormDialogRequest, keepOnNavigation = false): Promise<unknown> {
    return this.formDialog.open(request, keepOnNavigation);
  }
}
