import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query';
import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { MenuApi } from '../api/menuApi';
import type { ArchElement } from '../api/types/archElement';
import { RecordMutations } from '../data/recordMutations';
import { ArchButtonRunner } from './archButtonRunner';
import { RecordButtonHost } from './recordButtonHost';

describe('ArchButtonRunner', () => {
  let backend: ContactsBackend;
  let navigated: string[];
  let opened: number;

  beforeEach(async () => {
    backend = new ContactsBackend();
    backend.server.install();
    ComponentTesting.configure();
    navigated = [];
    opened = 0;
    vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockImplementation((url) => {
      navigated.push(String(url));
      return Promise.resolve(true);
    });
    await TestBed.inject(QueryClient).query(TestBed.inject(MenuApi).navigationQuery());
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  function cardHost(): RecordButtonHost {
    return new RecordButtonHost(
      TestBed.inject(RecordMutations),
      () => ContactsBackend.model,
      () => 6,
      () => backend.trail(),
      () => {
        opened++;
      },
    );
  }

  function button(attrs: Record<string, string>): ArchElement {
    return { tag: 'button', attrs, children: [] };
  }

  it('calls a card method with its context and opens the window action it answers above the screen', async () => {
    backend.methodAnswers['action_verify'] = { type: 'ir.actions.act_window', res_model: 'res.partner', res_id: 5 };
    await TestBed.inject(ArchButtonRunner).run(
      button({ type: 'object', name: 'action_verify', context: '{"dict":{"name":{"field":"name"}}}' }),
      { id: 6, name: 'Acme' },
      cardHost(),
    );
    expect(backend.server.bodies('/models/res.partner/call/action_verify')).toEqual([
      { ids: [6], arguments: { name: 'Acme' } },
    ]);
    expect(navigated).toEqual([expect.stringMatching(/^\/crisol\/contacts.*\/5$/)]);
  });

  it('opens the card for type open and the action a type action names', async () => {
    const runner = TestBed.inject(ArchButtonRunner);
    await runner.run(button({ type: 'open' }), {}, cardHost());
    expect(opened).toBe(1);
    await runner.run(button({ type: 'action', name: String(backend.action.id) }), {}, cardHost());
    expect(navigated).toEqual([expect.stringMatching(/^\/crisol\/contacts/)]);
  });
});
