import { inject, isDevMode, provideAppInitializer, type EnvironmentProviders } from '@angular/core';
import { provideTransloco, TranslocoService } from '@jsverse/transloco';
import { firstValueFrom } from 'rxjs';
import { LocaleStore } from './localeStore';
import { StaticTranslationLoader } from './staticTranslationLoader';

export function provideI18n(): EnvironmentProviders[] {
  return [
    ...provideTransloco({
      config: {
        availableLangs: ['es', 'en'],
        defaultLang: 'es',
        fallbackLang: 'es',
        reRenderOnLangChange: true,
        prodMode: !isDevMode(),
        missingHandler: { logMissingKey: isDevMode() },
      },
      loader: StaticTranslationLoader,
    }),
    provideAppInitializer(() => {
      const transloco = inject(TranslocoService);
      inject(LocaleStore);
      return Promise.all(['es', 'en'].map((language) => firstValueFrom(transloco.load(language))));
    }),
  ];
}
