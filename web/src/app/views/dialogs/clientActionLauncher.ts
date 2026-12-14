import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ClientActionOpener } from '../../core/actions/clientActionOpener';
import { InstalledAddons } from '../../core/registry/installedAddons';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { DialogService } from '../../design/dialog/dialogService';

@Injectable()
export class ClientActionLauncher extends ClientActionOpener {
  private readonly dialogs = inject(DialogService);
  private readonly addons = inject(InstalledAddons);
  private readonly transloco = inject(TranslocoService);
  private readonly definitions = (inject(RegistryTokens.clientActions, { optional: true }) ?? []).flat();

  async open(tag: string, params: Record<string, unknown>): Promise<boolean> {
    const definition = this.addons.filter(this.definitions).find((candidate) => candidate.tag === tag);
    if (!definition) {
      return false;
    }
    const component = await this.addons.load(definition);
    await this.dialogs.open(component, { label: this.transloco.translate(definition.label), data: params });
    return true;
  }
}
