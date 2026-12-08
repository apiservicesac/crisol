import { TestBed } from '@angular/core/testing';
import { PendingRequests } from '../../core/api/pendingRequests';
import { ComponentTesting } from '../../../testing/componentTesting';
import { LoadingIndicator } from './loadingIndicator';

describe('LoadingIndicator', () => {
  beforeEach(() => {
    ComponentTesting.configure();
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  function shown(testing: ComponentTesting<LoadingIndicator>): boolean {
    testing.fixture.detectChanges();
    return testing.query('[role="status"]') !== null;
  }

  it('shows only once a request lasts longer than its delay, and hides when it is answered', async () => {
    const testing = ComponentTesting.create(LoadingIndicator);
    let answer: () => void = () => undefined;
    const request = TestBed.inject(PendingRequests).track(() => new Promise<void>((resolve) => (answer = resolve)));
    expect(shown(testing)).toBe(false);
    vi.advanceTimersByTime(LoadingIndicator.delayMs - 1);
    expect(shown(testing)).toBe(false);
    vi.advanceTimersByTime(1);
    expect(shown(testing)).toBe(true);
    answer();
    await request;
    expect(shown(testing)).toBe(false);
  });

  it('never shows for a request answered within its delay', async () => {
    const testing = ComponentTesting.create(LoadingIndicator);
    let answer: () => void = () => undefined;
    const request = TestBed.inject(PendingRequests).track(() => new Promise<void>((resolve) => (answer = resolve)));
    expect(shown(testing)).toBe(false);
    vi.advanceTimersByTime(LoadingIndicator.delayMs / 2);
    answer();
    await request;
    expect(shown(testing)).toBe(false);
    vi.advanceTimersByTime(LoadingIndicator.delayMs);
    expect(shown(testing)).toBe(false);
  });
});
