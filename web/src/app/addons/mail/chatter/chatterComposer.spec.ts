import { TestBed } from '@angular/core/testing';
import { ChatterComposer } from './chatterComposer';
import { configureChatter, settle } from '../../../../testing/chatterTesting';

describe('ChatterComposer', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('mentions a contact and posts the message with them as recipient', async () => {
    const received = configureChatter({
      '/models/res.partner/name_search': () => ({ results: [[7, 'Ana Torres']] }),
      '/models/res.partner/call/message_post': () => ({ result: 12 }),
    });
    const fixture = TestBed.createComponent(ChatterComposer);
    fixture.componentRef.setInput('model', 'res.partner');
    fixture.componentRef.setInput('recordId', 5);
    let posted = false;
    fixture.componentInstance.posted.subscribe(() => (posted = true));
    await settle(fixture);
    const element: unknown = fixture.nativeElement;
    const editor = element instanceof HTMLElement ? element.querySelector('textarea') : null;
    if (!(editor instanceof HTMLTextAreaElement)) {
      throw new Error('the composer has no editor');
    }
    editor.value = 'Thanks @an';
    editor.setSelectionRange(10, 10);
    editor.dispatchEvent(new Event('input'));
    await settle(fixture);
    const option = element instanceof HTMLElement ? element.querySelector('[role=option]') : null;
    expect(option?.textContent).toContain('Ana Torres');
    option?.dispatchEvent(new MouseEvent('mousedown'));
    await settle(fixture);
    expect(editor.value).toBe('Thanks @Ana Torres ');

    editor.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true }));
    await settle(fixture);
    const post = received.find((request) => request.path === '/models/res.partner/call/message_post');
    expect(post?.body).toEqual({
      ids: [5],
      arguments: {
        body: '<p>Thanks @Ana Torres</p>',
        subtype_xmlid: 'mail.mt_comment',
        partner_ids: [7],
        attachment_ids: [],
      },
    });
    expect(posted).toBe(true);
  });
});
