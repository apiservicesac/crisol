import { TestBed } from '@angular/core/testing';
import { PendingRequests } from './pendingRequests';

describe('PendingRequests', () => {
  it('is active while any request is on its way, answered or failed', async () => {
    const pending = TestBed.inject(PendingRequests);
    let answer: (value: string) => void = () => undefined;
    let fail: (reason: Error) => void = () => undefined;
    const answered = pending.track(() => new Promise<string>((resolve) => (answer = resolve)));
    const failed = pending.track(() => new Promise<string>((_resolve, reject) => (fail = reject)));
    expect(pending.active()).toBe(true);
    answer('done');
    await expect(answered).resolves.toBe('done');
    expect(pending.active()).toBe(true);
    fail(new Error('down'));
    await expect(failed).rejects.toThrow('down');
    expect(pending.active()).toBe(false);
  });
});
