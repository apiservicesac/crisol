import { TestBed } from '@angular/core/testing';
import { ChatterPanel } from './chatterPanel';
import { configureChatter, sampleThread, settle, text } from './chatterTesting';

describe('ChatterPanel', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('shows the messages, tracked changes, followers and activities of a thread', async () => {
    configureChatter({
      '/models/res.partner/call/mail_thread_data': () => ({ result: sampleThread() }),
      '/actions': () => [],
    });
    const fixture = TestBed.createComponent(ChatterPanel);
    fixture.componentRef.setInput('trail', []);
    fixture.componentRef.setInput('model', 'res.partner');
    fixture.componentRef.setInput('recordId', 5);
    await settle(fixture);
    const shown = text(fixture);
    expect(shown).toContain('chatter.sendMessage');
    expect(shown).toContain('chatter.logNote');
    expect(shown).toContain('+51 1 555');
    expect(shown).toContain('(Phone)');
    expect(shown).toContain('Call them back');
    expect(shown).toContain('offer.pdf');
    expect(shown).toContain('mail.note');
    expect(shown).toContain('Confirm the order');
    expect(shown).toContain('mail.dueToday');
    expect(shown).toContain('mail.following');
  });

  it('shows the history of records without a thread', async () => {
    configureChatter({
      '/models/res.company/history': () => ({
        entries: [
          {
            id: 1,
            date: '2026-12-06T10:00:00Z',
            user: [2, 'Admin'],
            operation: 'write',
            method: false,
            changes: [{ field: 'city', label: 'City', old: 'Lima', new: 'Cusco' }],
          },
        ],
      }),
      '/actions': () => [],
    });
    const fixture = TestBed.createComponent(ChatterPanel);
    fixture.componentRef.setInput('trail', []);
    fixture.componentRef.setInput('model', 'res.company');
    fixture.componentRef.setInput('recordId', 1);
    await settle(fixture);
    const shown = text(fixture);
    expect(shown).toContain('Cusco');
    expect(shown).not.toContain('chatter.sendMessage');
  });
});
