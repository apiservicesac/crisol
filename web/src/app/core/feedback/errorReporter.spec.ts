import { TestBed } from '@angular/core/testing';
import { signal } from '@angular/core';
import { ComponentTesting } from '../../../testing/componentTesting';
import { ApiError } from '../api/apiError';
import { QueryClientFactory } from '../api/queryClientFactory';
import { ErrorReporter } from './errorReporter';
import { ToastStore } from './toastStore';

describe('ErrorReporter', () => {
  beforeEach(() => {
    ComponentTesting.configure();
  });

  function toasts(): string[] {
    return TestBed.inject(ToastStore)
      .toasts()
      .map((toast) => toast.message);
  }

  it('shows server messages, and our own text for transport failures', () => {
    const reporter = TestBed.inject(ErrorReporter);
    reporter.report(new ApiError(403, 'access_denied', 'You may not read contacts.'));
    reporter.report(new ApiError(0, 'network', 'network'));
    reporter.report(new ApiError(401, 'not_authenticated', 'Log in.'));
    expect(toasts()).toEqual(['You may not read contacts.', expect.stringContaining('errors.network')]);
  });

  it('hands validation errors to the screen that shows them', () => {
    const shown: string[] = [];
    TestBed.inject(ErrorReporter).report(new ApiError(422, 'validation', 'The email is not valid.'), (message) => {
      shown.push(message);
    });
    expect(shown).toEqual(['The email is not valid.']);
    expect(toasts()).toEqual([]);
  });

  it('runs an operation while busy and reports its failure', async () => {
    const busy = signal(false);
    const reporter = TestBed.inject(ErrorReporter);
    expect(await reporter.attempt(() => Promise.resolve(), busy)).toBe(true);
    expect(await reporter.attempt(() => Promise.reject(new ApiError(409, 'conflict', 'Taken.')), busy)).toBe(false);
    expect(busy()).toBe(false);
    expect(toasts()).toEqual(['Taken.']);
  });

  it('reports failed queries unless their screen shows the error', async () => {
    const queryClient = TestBed.runInInjectionContext(() => QueryClientFactory.create());
    const failure = () => Promise.reject(new ApiError(403, 'access_denied', 'No access.'));
    await queryClient.query({ queryKey: ['shown'], queryFn: failure, retry: false }).catch(() => undefined);
    await queryClient
      .query({ queryKey: ['inline'], queryFn: failure, retry: false, meta: { errorDisplay: 'inline' } })
      .catch(() => undefined);
    expect(toasts()).toEqual(['No access.']);
  });
});
