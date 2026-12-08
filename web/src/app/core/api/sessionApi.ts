import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { SecondFactorChallenge } from './types/secondFactorChallenge';
import type { SessionInfo } from './types/sessionInfo';

@Injectable({ providedIn: 'root' })
export class SessionApi {
  static readonly queryKey = ['session'] as const;
  private readonly client = inject(ApiClient);

  sessionQuery() {
    return queryOptions({
      queryKey: SessionApi.queryKey,
      queryFn: () => this.client.get<SessionInfo>('/session'),
      staleTime: Infinity,
      retry: false,
      // Without a session the guard leads to the login.
      meta: { errorDisplay: 'silent' },
    });
  }

  /** The session, or the second factor still due (`docs/03-api.md`). */
  login(login: string, password: string): Promise<SessionInfo | SecondFactorChallenge> {
    return this.client.post<SessionInfo | SecondFactorChallenge>('/session/login', { login, password });
  }

  /** The code of a pending login's second factor; `remember` trusts this browser. */
  verifySecondFactor(code: string, remember: boolean): Promise<SessionInfo> {
    return this.client.post<SessionInfo>('/session/mfa', { code, remember });
  }

  resendSecondFactor(): Promise<void> {
    return this.client.post<undefined>('/session/mfa/resend', {});
  }

  logout(): Promise<void> {
    return this.client.post<undefined>('/session/logout', {});
  }
}
