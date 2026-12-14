import type { Provider } from '@angular/core';
import { RegistryTokens } from '../../core/registry/registryTokens';

export function provideAnalytic(): Provider[] {
  return [
    RegistryTokens.provideFieldWidgets([
      {
        name: 'analytic_distribution',
        module: 'analytic',
        load: () => import('./analyticDistributionWidget').then((loaded) => loaded.AnalyticDistributionWidget),
      },
    ]),
  ];
}
