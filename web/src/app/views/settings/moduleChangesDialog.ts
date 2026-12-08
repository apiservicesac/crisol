import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { Dialog } from '../../design/dialog/dialog';
import type { ModuleChanges } from './moduleChanges';

/** Asks before saving settings that install or uninstall modules, listing them with their dependencies. */
@Component({
  selector: 'crisol-module-changes-dialog',
  imports: [Button, Dialog, TranslocoPipe],
  template: `
    <crisol-dialog size="sm" [title]="'settings.modulesTitle' | transloco">
      @if (changes.install.length > 0) {
        <p class="font-medium text-ink">{{ 'settings.modulesInstall' | transloco }}</p>
        <ul class="mt-1 mb-3 list-disc pl-5">
          @for (module of changes.install; track module.name) {
            <li>
              <span class="text-ink">{{ module.summary }}</span><code class="block text-sm text-subtle">{{
                module.name
              }}</code>
            </li>
          }
        </ul>
      }
      @if (changes.uninstall.length > 0) {
        <p class="font-medium text-ink">{{ 'settings.modulesUninstall' | transloco }}</p>
        <ul class="mt-1 mb-3 list-disc pl-5">
          @for (module of changes.uninstall; track module.name) {
            <li>
              <span class="text-ink">{{ module.summary }}</span><code class="block text-sm text-subtle">{{
                module.name
              }}</code>
            </li>
          }
        </ul>
        <p>{{ 'settings.modulesUninstallWarning' | transloco }}</p>
      }
      <ng-container dialogActions>
        <button
          crisol-button
          type="button"
          cdkFocusInitial
          [variant]="changes.uninstall.length > 0 ? 'danger' : 'primary'"
          (click)="dialogRef.close(true)"
        >
          {{ 'settings.modulesConfirm' | transloco }}
        </button>
        <button crisol-button type="button" (click)="dialogRef.close(false)">{{ 'common.cancel' | transloco }}</button>
      </ng-container>
    </crisol-dialog>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ModuleChangesDialog {
  protected readonly changes = inject<ModuleChanges>(DIALOG_DATA);
  protected readonly dialogRef = inject<DialogRef<boolean>>(DialogRef);
}
