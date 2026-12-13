import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { RecordApi } from '../../core/api/recordApi';
import { ServerJson } from '../../core/api/serverJson';
import { BooleanText } from '../../core/format/booleanText';
import { DialogService } from '../../design/dialog/dialogService';
import type { ModuleChanges } from './moduleChanges';
import { ModuleChangesDialog } from './moduleChangesDialog';

@Injectable()
export class SettingsModuleChanges {
  static readonly modulePrefix = 'module_';

  private readonly recordApi = inject(RecordApi);
  private readonly dialogs = inject(DialogService);
  private readonly transloco = inject(TranslocoService);

  async confirm(model: string, changes: Record<string, unknown>): Promise<ModuleChanges | null> {
    const install: string[] = [];
    const uninstall: string[] = [];
    for (const [name, value] of Object.entries(changes)) {
      if (name.startsWith(SettingsModuleChanges.modulePrefix)) {
        const module = name.slice(SettingsModuleChanges.modulePrefix.length);
        (BooleanText.isTrue(value) ? install : uninstall).push(module);
      }
    }
    if (install.length === 0 && uninstall.length === 0) {
      return { install: [], uninstall: [] };
    }
    const planned = ServerJson.trustServerJson<ModuleChanges>(
      await this.recordApi.call(model, 'module_changes', [], { install, uninstall }),
    );
    if (planned.install.length === 0 && planned.uninstall.length === 0) {
      return planned;
    }
    const confirmed = await this.dialogs.open<boolean, ModuleChanges>(ModuleChangesDialog, {
      label: this.transloco.translate('settings.modulesTitle'),
      data: planned,
    });
    return confirmed === true ? planned : null;
  }
}
