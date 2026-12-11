import { DOCUMENT } from '@angular/common';
import { Injectable, inject } from '@angular/core';

/**
 * A page left open across a new build asks for code files that are gone: the server answers 404 and the import
 * fails. The page then reloads once to pick up the new build. A second failure within `retryWindowMs` is reported
 * instead, so a real outage never loops.
 */
@Injectable({ providedIn: 'root' })
export class StaleBuildRecovery {
  static readonly storageKey = 'crisol.staleBuildReloadAt';
  static readonly retryWindowMs = 30_000;
  /** What browsers say when a lazily imported module cannot be fetched (Chromium, Firefox, Safari). */
  static readonly failedImport =
    /Failed to fetch dynamically imported module|error loading dynamically imported module|Importing a module script failed/i;

  private readonly document = inject(DOCUMENT);

  /** Reloads the page when `error` is a failed code import and no reload was tried just before; tells whether it did. */
  recover(error: unknown): boolean {
    if (!StaleBuildRecovery.failedImport.test(StaleBuildRecovery.messageOf(error))) {
      return false;
    }
    const storage = this.document.defaultView?.sessionStorage;
    const now = Date.now();
    const lastAttempt = Number(storage?.getItem(StaleBuildRecovery.storageKey) ?? 0);
    if (now - lastAttempt < StaleBuildRecovery.retryWindowMs) {
      return false;
    }
    storage?.setItem(StaleBuildRecovery.storageKey, String(now));
    this.document.location.reload();
    return true;
  }

  /** The message of an error, of the error a promise was rejected with, or of its cause. */
  private static messageOf(error: unknown): string {
    if (error instanceof Error) {
      return `${error.message} ${StaleBuildRecovery.messageOf(error.cause)}`;
    }
    if (typeof error === 'object' && error !== null && 'rejection' in error) {
      return StaleBuildRecovery.messageOf(error.rejection);
    }
    return typeof error === 'string' ? error : '';
  }
}
