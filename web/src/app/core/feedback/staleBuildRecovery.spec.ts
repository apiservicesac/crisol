import { DOCUMENT } from '@angular/common';
import { TestBed } from '@angular/core/testing';
import { StaleBuildRecovery } from './staleBuildRecovery';

describe('StaleBuildRecovery', () => {
  let reloads: number;

  beforeEach(() => {
    reloads = 0;
    sessionStorage.clear();
    const fakeDocument = {
      defaultView: window,
      location: {
        reload: () => {
          reloads += 1;
        },
      },
    };
    TestBed.configureTestingModule({ providers: [{ provide: DOCUMENT, useValue: fakeDocument }] });
  });

  const failedImport = new TypeError('Failed to fetch dynamically imported module: https://erp.example/chunk-AB12.js');

  it('reloads once when a code import fails, then reports the next failure', () => {
    const recovery = TestBed.inject(StaleBuildRecovery);
    expect(recovery.recover(failedImport)).toBe(true);
    expect(recovery.recover(failedImport)).toBe(false);
    expect(reloads).toBe(1);
  });

  it('reads the failure inside a rejected promise', () => {
    const recovery = TestBed.inject(StaleBuildRecovery);
    expect(recovery.recover({ rejection: failedImport })).toBe(true);
  });

  it('leaves every other error to the reporter', () => {
    const recovery = TestBed.inject(StaleBuildRecovery);
    expect(recovery.recover(new Error('Cannot read properties of undefined'))).toBe(false);
    expect(reloads).toBe(0);
  });
});
