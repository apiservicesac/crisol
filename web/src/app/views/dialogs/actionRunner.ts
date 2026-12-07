import { Dialog } from '@angular/cdk/dialog';
import { Injectable, inject } from '@angular/core';
import { Router } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query';
import { firstValueFrom } from 'rxjs';
import { isRecordObject, trustServerJson } from '../../core/api/narrow';
import type { WindowAction } from '../../core/api/types/menuItem';
import type { ClientActionResult, MethodAction, WindowActionResult } from '../../core/api/types/methodAction';
import { SimulationStore } from '../../core/session/simulationStore';
import { ToastStore } from '../../core/feedback/toastStore';
import type { FormDialogRequest } from './formDialogRequest';

/** Opens a window action in the main area: its model and record. */
export type CurrentActionOpener = (model: string, resId: number | null) => Promise<void>;

/**
 * Follows what a method answered, as Odoo's action service: `reload` reloads the page, `display_notification` shows
 * its message as a toast, `see_as_user` shows the
 * application as another user, a window action with `target: new` opens its form in a dialog (and follows what that
 * dialog's buttons answer), any other window action opens in the main area.
 */
@Injectable({ providedIn: 'root' })
export class ActionRunner {
  static readonly reloadTag = 'reload';
  static readonly seeAsUserTag = 'see_as_user';
  static readonly notificationTag = 'display_notification';
  static readonly dialogTarget = 'new';
  /** Context key naming the field of a bound action's wizard that receives the record it was opened from. */
  static readonly activeIdField = 'active_id_field';

  private readonly dialog = inject(Dialog);
  private readonly simulation = inject(SimulationStore);
  private readonly queryClient = inject(QueryClient);
  private readonly router = inject(Router);
  private readonly toastStore = inject(ToastStore);

  async run(result: unknown, openCurrent: CurrentActionOpener | null = null, keepOnNavigation = false): Promise<void> {
    if (!isRecordObject(result)) {
      return;
    }
    const action = trustServerJson<MethodAction>(result);
    if (action.type === 'ir.actions.client') {
      await this.runClientAction(action);
    } else if (action.type === 'ir.actions.act_window') {
      const resId = typeof action.res_id === 'number' ? action.res_id : null;
      if (action.target === ActionRunner.dialogTarget) {
        await this.run(await this.openDialog(action, resId, keepOnNavigation), openCurrent, keepOnNavigation);
      } else if (openCurrent) {
        await openCurrent(action.res_model, resId);
      }
    }
  }

  /**
   * A window action of the menus or of a form's gear that opens in a dialog: its form on a new record, which gets the
   * record it was opened from in the field its context names (`active_id_field`). The dialog stays while the page
   * behind it changes.
   */
  async openAction(action: WindowAction, activeId: number | null = null): Promise<void> {
    const activeField = action.context[ActionRunner.activeIdField];
    const context =
      typeof activeField === 'string' && activeId !== null
        ? { ...action.context, [`default_${activeField}`]: activeId }
        : action.context;
    await this.run(
      {
        type: 'ir.actions.act_window',
        res_model: action.model,
        name: action.name,
        target: ActionRunner.dialogTarget,
        context,
        views: [[false, 'form']],
      },
      null,
      true,
    );
  }

  private async runClientAction(action: ClientActionResult): Promise<void> {
    if (action.tag === ActionRunner.reloadTag) {
      window.location.reload();
    } else if (action.tag === ActionRunner.notificationTag) {
      const message = action.params?.['message'];
      const danger = action.params?.['type'] === 'danger' || action.params?.['type'] === 'warning';
      if (typeof message === 'string') {
        this.toastStore.show(danger ? 'danger' : 'success', message);
      }
    } else if (action.tag === ActionRunner.seeAsUserTag) {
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
  async openFormDialog(request: FormDialogRequest, keepOnNavigation = false): Promise<unknown> {
    // Loaded on demand: the dialog renders forms, whose widgets run actions through this service.
    const { FormDialog } = await import('./formDialog');
    const dialogRef = this.dialog.open<unknown, FormDialogRequest>(FormDialog, {
      data: request,
      ariaLabel: request.title,
      backdropClass: 'bg-overlay',
      closeOnNavigation: !keepOnNavigation,
    });
    return (await firstValueFrom(dialogRef.closed)) ?? null;
  }
}
