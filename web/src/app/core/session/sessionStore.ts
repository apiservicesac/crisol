import { Injectable, computed, inject } from '@angular/core';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { QueryKeys } from '../api/queryKeys';
import { SessionApi } from '../api/sessionApi';
import { SignupApi } from '../api/signupApi';
import type { SecondFactorChallenge } from '../api/types/secondFactorChallenge';
import type { SessionInfo } from '../api/types/sessionInfo';

@Injectable({ providedIn: 'root' })
export class SessionStore {
  private readonly sessionApi = inject(SessionApi);
  private readonly signupApi = inject(SignupApi);
  private readonly queryClient = inject(QueryClient);
  // Reads what `ensureSession` (the route guard) and `login` put in the cache; it never fetches on its own.
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  readonly user = computed(() => this.session.data()?.user ?? null);
  readonly company = computed(() => this.session.data()?.company ?? null);
  readonly companies = computed(() => this.session.data()?.companies ?? []);

  /** Resolves the session, or null when nobody is logged in. */
  async ensureSession(): Promise<SessionInfo | null> {
    try {
      return await this.queryClient.query(this.sessionApi.sessionQuery());
    } catch {
      return null;
    }
  }

  /** Logs in; resolves to the second factor still due, null once the session is open. */
  async login(login: string, password: string): Promise<SecondFactorChallenge | null> {
    const outcome = await this.sessionApi.login(login, password);
    if ('mfa' in outcome) {
      return outcome;
    }
    this.opened(outcome);
    return null;
  }

  /** Sets the password of a signup link and logs in, like `login`. */
  async signup(token: string, password: string): Promise<SecondFactorChallenge | null> {
    const outcome = await this.signupApi.signup(token, password);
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
    await this.sessionApi.logout().catch(() => undefined);
    this.forgetOtherQueries();
    await this.queryClient.resetQueries({ queryKey: QueryKeys.session() });
  }

  /**
   * Drops every cached answer of the previous user but the session itself, whose query object the stores observing
   * it stay subscribed to: removing it (`clear()`) would leave them on a dead query until the page reloads.
   */
  private forgetOtherQueries(): void {
    this.queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== QueryKeys.session()[0] });
  }
}
