import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { Button } from '../../../../design/button/button';
import { ToastStore } from '../../../../core/feedback/toastStore';
import { FieldWidget } from '../fieldWidget';

/** Odoo's `CopyClipboardChar`: a text shown as is with a button that copies it, such as a new API key. */
@Component({
  selector: 'crisol-copy-clipboard-widget',
  imports: [Button, TranslocoPipe],
  template: `
    <div class="flex items-center gap-2 rounded-md border border-line bg-sunken px-2 py-1.5">
      <code class="min-w-0 flex-1 font-mono text-sm break-all text-ink" [id]="inputId()">{{ text() }}</code>
      <button crisol-button type="button" icon="copy" [disabled]="text() === ''" (click)="copy()">
        {{ 'form.copy' | transloco }}
      </button>
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CopyClipboardWidget extends FieldWidget {
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);

  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });

  protected async copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(this.text());
      this.toastStore.show('success', this.transloco.translate('form.copied'));
    } catch {
      this.toastStore.show('danger', this.transloco.translate('form.copyFailed'));
    }
  }
}
