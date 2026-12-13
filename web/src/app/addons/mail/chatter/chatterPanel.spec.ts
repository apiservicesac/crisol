import { TestBed } from '@angular/core/testing';
import { ChatterPanel } from './chatterPanel';
import { configureChatter, sampleThread, settle, text } from '../../../../testing/chatterTesting';

describe('ChatterPanel', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('shows the messages, tracked changes, followers and activities of a thread', async () => {
    configureChatter({
      '/models/res.partner/call/mail_thread_data': () => ({ result: sampleThread() }),
      '/navigation': () => ({ actions: [], menus: [] }),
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
    expect(shown).toContain('mail.activity');
  });
});
