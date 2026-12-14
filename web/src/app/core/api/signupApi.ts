import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { SecondFactorChallenge } from './types/secondFactorChallenge';
import type { SessionInfo } from './types/sessionInfo';

export interface SignupOptions {
  reset_password: boolean;
  uninvited_signup: boolean;
}

export interface SignupInfo {
  token: string;
  name: string;
  login: string;
}

@Injectable({ providedIn: 'root' })
export class SignupApi {
  private readonly client = inject(ApiClient);

  info(token: string): Promise<SignupInfo> {
    return this.client.get<SignupInfo>(`/auth/signup?token=${encodeURIComponent(token)}`);
  }

  signup(token: string, password: string): Promise<SessionInfo | SecondFactorChallenge> {
    return this.client.post<SessionInfo | SecondFactorChallenge>('/auth/signup', { token, password });
  }

  optionsQuery() {
    return queryOptions({
      queryKey: ['signupOptions'] as const,
      queryFn: () => this.client.get<SignupOptions>('/auth/signup_options'),
      staleTime: 5 * 60_000,
      retry: false,
      meta: { errorDisplay: 'silent' },
    });
  }

  signupFree(name: string, login: string, password: string): Promise<SessionInfo | SecondFactorChallenge> {
    return this.client.post<SessionInfo | SecondFactorChallenge>('/auth/signup_free', { name, login, password });
  }

  async requestReset(login: string): Promise<void> {
    await this.client.post<undefined>('/auth/reset_password', { login });
  }
}
