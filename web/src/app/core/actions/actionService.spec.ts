import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { ComponentTesting } from '../../../testing/componentTesting';
import type { WindowAction } from '../api/types/menuItem';
import { SimulationStore } from '../session/simulationStore';
import { ToastStore } from '../feedback/toastStore';
import { ActionService } from './actionService';
import { FormDialogOpener } from './formDialogOpener';
import type { FormDialogRequest } from './formDialogRequest';

describe('ActionService', () => {
  let opened: FormDialogRequest[];
  let dialogAnswers: unknown[];
  let toasts: string[];

  beforeEach(() => {
    opened = [];
    dialogAnswers = [];
    toasts = [];
    const formDialog: FormDialogOpener = {
      open: (request: FormDialogRequest) => {
        opened.push(request);
        return Promise.resolve(dialogAnswers.shift() ?? null);
      },
    };
    const toastStore: Pick<ToastStore, 'show'> = {
      show: (_tone, message) => {
        toasts.push(message);
      },
    };
    ComponentTesting.configure([
      { provide: FormDialogOpener, useValue: formDialog },
      { provide: ToastStore, useValue: toastStore },
    ]);
  });

  afterEach(() => {
    sessionStorage.clear();
  });

  it('ignores answers that are no action', async () => {
    await TestBed.inject(ActionService).run(true);
    await TestBed.inject(ActionService).run(null);
    expect(opened).toEqual([]);
  });

  it('shows a notification as a toast', async () => {
    await TestBed.inject(ActionService).run({
      type: 'ir.actions.client',
      tag: 'display_notification',
      params: { message: 'Connection test succeeded', type: 'success' },
    });
    expect(toasts).toEqual(['Connection test succeeded']);
  });

  it('opens a window action in the main area through the opener', async () => {
    const opener = vi.fn(() => Promise.resolve());
    await TestBed.inject(ActionService).run(
      { type: 'ir.actions.act_window', res_model: 'res.partner', res_id: 3 },
      opener,
    );
    expect(opener).toHaveBeenCalledWith('res.partner', 3);
  });

  it('opens a target new action in a dialog and follows what its button answers', async () => {
    dialogAnswers.push({ type: 'ir.actions.client', tag: 'display_notification', params: { message: 'Sent' } });
    await TestBed.inject(ActionService).run({
      type: 'ir.actions.act_window',
      res_model: 'sms.composer',
      name: 'Send SMS',
      target: 'new',
      context: { default_number: '+51 1 555' },
      views: [['sms.sms_composer_view_form', 'form']],
    });
    expect(opened).toEqual([
      {
        model: 'sms.composer',
        resId: null,
        title: 'Send SMS',
        context: { default_number: '+51 1 555' },
        viewXmlId: 'sms.sms_composer_view_form',
      },
    ]);
    expect(toasts).toEqual(['Sent']);
  });

  it('gives a bound wizard the record it was opened from', async () => {
    const action: WindowAction = {
      id: 8,
      xml_id: 'base.action_explain_access',
      path: 'explain-access',
      name: 'Explain Access',
      model: 'explain.access',
      view_modes: ['form'],
      domain: [],
      context: { active_id_field: 'user_id' },
      target: 'new',
      binding_model: 'res.users',
      help: false,
    };
    await TestBed.inject(ActionService).openAction(action, 2);
    expect(opened[0]?.context).toEqual({ active_id_field: 'user_id', default_user_id: 2 });
  });

  it('starts seeing the application as another user', async () => {
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    await TestBed.inject(ActionService).run({
      type: 'ir.actions.client',
      tag: 'see_as_user',
      params: { user_id: 6, name: 'Demo' },
    });
    expect(TestBed.inject(SimulationStore).user()).toEqual({ id: 6, name: 'Demo' });
    expect(navigate).toHaveBeenCalledWith('/crisol');
  });
});
