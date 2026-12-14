import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query';
import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { MenuApi } from '../api/menuApi';
import { RecordMutations } from '../data/recordMutations';
import { RecordButtonHost } from './recordButtonHost';
import type { WindowAction } from '../api/types/menuItem';
import { SimulationStore } from '../session/simulationStore';
import { ToastStore } from '../feedback/toastStore';
import { ActionService } from './actionService';
import { FormDialogOpener } from './formDialogOpener';
import { UrlOpener, type UrlTarget } from './urlOpener';
import { ClientActionOpener } from './clientActionOpener';
import type { FormDialogRequest } from './formDialogRequest';

describe('ActionService', () => {
  let opened: FormDialogRequest[];
  let dialogAnswers: unknown[];
  let toasts: string[];
  let links: [string, UrlTarget][];
  let clientActions: [string, Record<string, unknown>][];

  beforeEach(() => {
    opened = [];
    dialogAnswers = [];
    toasts = [];
    links = [];
    clientActions = [];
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
      {
        provide: ClientActionOpener,
        useValue: {
          open: (tag: string, params: Record<string, unknown>) => {
            clientActions.push([tag, params]);
            return Promise.resolve(true);
          },
        },
      },
      {
        provide: UrlOpener,
        useValue: {
          open: (url: string, target: UrlTarget) => {
            links.push([url, target]);
            return true;
          },
        },
      },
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

  it('opens a URL action in a new window unless it says otherwise', async () => {
    await TestBed.inject(ActionService).run({ type: 'ir.actions.act_url', url: 'https://example.com/guide' });
    await TestBed.inject(ActionService).run({
      type: 'ir.actions.act_url',
      url: '/reports/jobs/7/content',
      target: 'download',
    });
    expect(links).toEqual([
      ['https://example.com/guide', 'new'],
      ['/reports/jobs/7/content', 'download'],
    ]);
  });

  it('hands the client actions it does not know to the ones modules register', async () => {
    await TestBed.inject(ActionService).run({
      type: 'ir.actions.client',
      tag: 'mail_template_preview',
      params: { template_id: 4 },
    });
    expect(clientActions).toEqual([['mail_template_preview', { template_id: 4 }]]);
  });

  it('shows a notification as a toast', async () => {
    await TestBed.inject(ActionService).run({
      type: 'ir.actions.client',
      tag: 'display_notification',
      params: { message: 'Connection test succeeded', type: 'success' },
    });
    expect(toasts).toEqual(['Connection test succeeded']);
  });

  it('opens a window action above the screen of the button that answered it', async () => {
    const backend = new ContactsBackend();
    backend.server.install();
    await TestBed.inject(QueryClient).query(TestBed.inject(MenuApi).navigationQuery());
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    const host = new RecordButtonHost(
      TestBed.inject(RecordMutations),
      () => 'res.partner',
      () => 5,
      () => backend.trail(5),
    );
    await TestBed.inject(ActionService).run(
      { type: 'ir.actions.act_window', res_model: 'res.partner', res_id: 3 },
      host,
    );
    expect(navigate).toHaveBeenCalledWith('/crisol/contacts/5/contacts/3');
    vi.unstubAllGlobals();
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
