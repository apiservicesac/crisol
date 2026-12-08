import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../icon/icon';
import type { IconName } from '../icon/iconSet';
import { ToastStore, type ToastTone } from '../../core/feedback/toastStore';

/** The toasts: top right under the navbar, each with the bar and the icon of its tone at its left. */
@Component({
  selector: 'crisol-toast-outlet',
  imports: [Icon, TranslocoPipe],
  template: `
    @for (toast of toastStore.toasts(); track toast.id) {
      <div
        class="relative grid animate-toast-in grid-cols-[20px_minmax(0,1fr)_24px] items-start gap-2.5 overflow-hidden
          rounded-lg border border-line bg-surface py-3 pr-2.5 pl-3.5 shadow-overlay before:absolute before:inset-y-0
          before:left-0 before:w-0.75 before:bg-current before:content-['']"
        [class]="toneClasses[toast.tone]"
        [attr.role]="toast.tone === 'danger' ? 'alert' : 'status'"
      >
        <crisol-icon class="mt-px" [name]="icons[toast.tone]" [size]="18" />
        <p class="m-0 leading-normal text-ink">{{ toast.message }}</p>
        <button
          type="button"
          class="grid size-6 place-items-center rounded-sm text-subtle hover:bg-hover hover:text-ink"
          [attr.aria-label]="'common.dismiss' | transloco"
          (click)="toastStore.dismiss(toast.id)"
        >
          <crisol-icon name="close" [size]="16" />
        </button>
      </div>
    }
  `,
  host: {
    class:
      'pointer-events-auto fixed top-[calc(var(--spacing-nav)+8px)] right-4 z-90 grid w-90 max-w-[calc(100vw-32px)] gap-2',
    'aria-live': 'polite',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ToastOutlet {
  protected readonly toastStore = inject(ToastStore);
  protected readonly toneClasses: Record<ToastTone, string> = {
    success: 'text-success',
    info: 'text-accent',
    warning: 'text-warning',
    danger: 'text-danger',
  };
  protected readonly icons: Record<ToastTone, IconName> = {
    success: 'success',
    info: 'info',
    warning: 'warning',
    danger: 'error',
  };
}
