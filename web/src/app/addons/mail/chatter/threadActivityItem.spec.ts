import { TestBed } from '@angular/core/testing';
import { configureChatter, sampleThread, settle, text } from '../../../../testing/chatterTesting';
import { ThreadActivityItem } from './threadActivityItem';

describe('ThreadActivityItem', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('marks the activity done with its feedback', async () => {
    const received = configureChatter({
      '/models/mail.activity/call/action_feedback': () => ({ result: true }),
    });
    const fixture = TestBed.createComponent(ThreadActivityItem);
    const [activity] = sampleThread().activities;
    fixture.componentRef.setInput('activity', activity);
    fixture.componentRef.setInput('canWrite', true);
    await settle(fixture);
    expect(text(fixture)).toContain('Call');
    const element: unknown = fixture.nativeElement;
    const buttons = element instanceof HTMLElement ? [...element.querySelectorAll('button')] : [];
    buttons.find((button) => button.textContent.includes('mail.markDone'))?.click();
    await settle(fixture);
    const feedback = element instanceof HTMLElement ? element.querySelector('textarea') : null;
    if (feedback instanceof HTMLTextAreaElement) {
      feedback.value = 'Called';
    }
    const done = element instanceof HTMLElement ? [...element.querySelectorAll('button')] : [];
    done.find((button) => button.textContent.includes('mail.done'))?.click();
    await settle(fixture);
    expect(received.find((request) => request.path.endsWith('action_feedback'))?.body).toEqual({
      ids: [4],
      arguments: { feedback: 'Called' },
    });
  });
});
