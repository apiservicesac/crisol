import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';
import { ToastStore, type ToastTone } from '../../core/feedback/toastStore';

/** The toasts, as Odoo's notifications: top right, each with the bar and icon of its tone. */
@Component({
  selector: 'crisol-toast-outlet',
  imports: [Icon, TranslocoPipe],
  template: `
    @for (toast of toastStore.toasts(); track toast.id) {
      <div
        class="flex items-start gap-2.5 rounded-md border border-l-4 border-line bg-surface p-3 shadow-overlay"
        [class]="toneClasses[toast.tone]"
        [attr.role]="toast.tone === 'danger' ? 'alert' : 'status'"
      >
        <crisol-icon class="mt-0.5" [name]="icons[toast.tone]" [size]="16" />
        <p class="flex-1 text-ink">{{ toast.message }}</p>
        <button
          type="button"
          class="text-subtle hover:text-ink"
          [attr.aria-label]="'common.dismiss' | transloco"
          (click)="toastStore.dismiss(toast.id)"
        >
          <crisol-icon name="close" [size]="16" />
        </button>
      </div>
    }
  `,
  host: {
    class: 'pointer-events-auto fixed top-14 right-4 z-50 flex w-[min(92vw,360px)] flex-col gap-2',
    'aria-live': 'polite',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ToastOutlet {
  protected readonly toastStore = inject(ToastStore);
  protected readonly toneClasses: Record<ToastTone, string> = {
    success: 'border-l-success text-success',
    info: 'border-l-info text-info',
    warning: 'border-l-warning text-warning',
    danger: 'border-l-danger text-danger',
  };
  protected readonly icons: Record<ToastTone, IconName> = {
    success: 'success',
    info: 'info',
    warning: 'warning',
    danger: 'error',
  };
}
