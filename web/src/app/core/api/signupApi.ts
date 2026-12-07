import { Injectable, inject } from '@angular/core';
import { ApiClient } from './apiClient';
import type { SecondFactorChallenge } from './types/secondFactorChallenge';
import type { SessionInfo } from './types/sessionInfo';

/** Whose account a signup link opens. */
export interface SignupInfo {
  token: string;
  name: string;
  login: string;
}

/** The pages of signup and password reset links, without a session (`auth_signup`, `docs/03-api.md`). */
@Injectable({ providedIn: 'root' })
export class SignupApi {
  private readonly client = inject(ApiClient);

  info(token: string): Promise<SignupInfo> {
    return this.client.get<SignupInfo>(`/auth/signup?token=${encodeURIComponent(token)}`);
  }

  /** Sets the password and logs the user in: the session, or the second factor still due. */
  signup(token: string, password: string): Promise<SessionInfo | SecondFactorChallenge> {
    return this.client.post<SessionInfo | SecondFactorChallenge>('/auth/signup', { token, password });
  }

  /** Emails a reset link to the user of a login or an email, if there is one. */
  async requestReset(login: string): Promise<void> {
    await this.client.post<undefined>('/auth/reset_password', { login });
  }
}
