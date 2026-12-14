import type { Provider } from '@angular/core';
import { RegistryTokens } from '../../core/registry/registryTokens';

export function provideBaseImport(): Provider[] {
  const module = 'base_import';
  return [
    RegistryTokens.provideClientActions([
      {
        tag: 'import',
        label: 'import.title',
        module,
        load: () => import('./importDialog').then((loaded) => loaded.ImportDialog),
      },
    ]),
  ];
}
