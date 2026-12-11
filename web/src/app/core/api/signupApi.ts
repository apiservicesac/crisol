import { Injectable, inject } from '@angular/core';
import { ApiClient } from './apiClient';
import type { SecondFactorChallenge } from './types/secondFactorChallenge';
import type { SessionInfo } from './types/sessionInfo';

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

  async requestReset(login: string): Promise<void> {
    await this.client.post<undefined>('/auth/reset_password', { login });
  }
}
