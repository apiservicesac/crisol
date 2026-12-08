import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../icon/icon';
import { ToastStore } from '../../core/feedback/toastStore';

@Component({
  selector: 'crisol-toast-outlet',
  imports: [Icon, TranslocoPipe],
  template: `
    @for (toast of toastStore.toasts(); track toast.id) {
      <div
        class="flex items-start gap-2.5 rounded-lg border border-line bg-surface p-3 text-base shadow-overlay"
        [attr.role]="toast.tone === 'danger' ? 'alert' : 'status'"
      >
        <span
          class="mt-0.5"
          [class.text-success]="toast.tone === 'success'"
          [class.text-danger]="toast.tone === 'danger'"
          [class.text-accent]="toast.tone === 'neutral'"
        >
          <crisol-icon [name]="toast.tone === 'danger' ? 'error' : 'check'" [size]="16" />
        </span>
        <p class="flex-1">{{ toast.message }}</p>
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
    class: 'pointer-events-auto fixed right-4 bottom-4 z-50 flex w-[min(92vw,360px)] flex-col gap-2',
    'aria-live': 'polite',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ToastOutlet {
  protected readonly toastStore = inject(ToastStore);
}
