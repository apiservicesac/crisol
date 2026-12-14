import { Injectable, computed, inject } from '@angular/core';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { QueryKeys } from '../api/queryKeys';
import { BusService } from '../bus/busService';
import { SessionApi } from '../api/sessionApi';
import { SignupApi } from '../api/signupApi';
import type { SecondFactorChallenge } from '../api/types/secondFactorChallenge';
import type { SessionInfo } from '../api/types/sessionInfo';

@Injectable({ providedIn: 'root' })
export class SessionStore {
  static readonly internalGroup = 'base.group_user';
  static readonly externalHome = '/my';

  private readonly sessionApi = inject(SessionApi);
  private readonly signupApi = inject(SignupApi);
  private readonly queryClient = inject(QueryClient);
  private readonly bus = inject(BusService);
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  readonly user = computed(() => this.session.data()?.user ?? null);
  readonly company = computed(() => this.session.data()?.company ?? null);
  readonly companies = computed(() => this.session.data()?.companies ?? []);
  readonly activeCompanyIds = computed(() => this.session.data()?.active_company_ids ?? []);
  readonly isInternal = computed(() => this.session.data()?.groups.includes(SessionStore.internalGroup) ?? false);

  async ensureSession(): Promise<SessionInfo | null> {
    try {
      return await this.queryClient.query(this.sessionApi.sessionQuery());
    } catch {
      return null;
    }
  }

  async login(login: string, password: string): Promise<SecondFactorChallenge | null> {
    const outcome = await this.sessionApi.login(login, password);
    if ('mfa' in outcome) {
      return outcome;
    }
    this.opened(outcome);
    return null;
  }

  async signup(token: string, password: string): Promise<SecondFactorChallenge | null> {
    const outcome = await this.signupApi.signup(token, password);
    if ('mfa' in outcome) {
      return outcome;
    }
    this.opened(outcome);
    return null;
  }

  async signupFree(name: string, login: string, password: string): Promise<SecondFactorChallenge | null> {
    const outcome = await this.signupApi.signupFree(name, login, password);
    if ('mfa' in outcome) {
      return outcome;
    }
    this.opened(outcome);
    return null;
  }

  async verifySecondFactor(code: string, remember: boolean): Promise<void> {
    this.opened(await this.sessionApi.verifySecondFactor(code, remember));
  }

  private opened(session: SessionInfo): void {
    this.forgetOtherQueries();
    this.queryClient.setQueryData(QueryKeys.session(), session);
  }

  async logout(): Promise<void> {
    this.bus.stop();
    await this.sessionApi.logout().catch(() => undefined);
    this.forgetOtherQueries();
    await this.queryClient.resetQueries({ queryKey: QueryKeys.session() });
  }

  private forgetOtherQueries(): void {
    this.queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== QueryKeys.session()[0] });
  }
}
