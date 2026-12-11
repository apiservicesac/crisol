import { Injectable, computed, effect, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { SessionApi } from '../api/sessionApi';

export type UiLanguage = 'es' | 'en';

@Injectable({ providedIn: 'root' })
export class LocaleStore {
  private readonly transloco = inject(TranslocoService);
  private readonly sessionApi = inject(SessionApi);
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  readonly localeTag = computed(() => (this.session.data()?.user.lang ?? 'es_PE').replace('_', '-'));
  readonly dateFormat = computed(() => this.session.data()?.lang_parameters.date_format ?? '%m/%d/%Y');
  readonly timeFormat = computed(() => this.session.data()?.lang_parameters.time_format ?? '%H:%M:%S');
  readonly uiLanguage = computed<UiLanguage>(() => (this.localeTag().startsWith('en') ? 'en' : 'es'));

  constructor() {
    effect(() => {
      const language = this.uiLanguage();
      this.transloco.setActiveLang(language);
      document.documentElement.lang = language;
    });
  }
}
