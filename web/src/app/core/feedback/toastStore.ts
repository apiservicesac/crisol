import { Injectable, signal } from '@angular/core';

/** Odoo's notification types: done, for information, to look at, failed. */
export type ToastTone = 'success' | 'info' | 'warning' | 'danger';

export interface Toast {
  id: number;
  tone: ToastTone;
  message: string;
}

@Injectable({ providedIn: 'root' })
export class ToastStore {
  static readonly visibleMilliseconds = 4500;
  private nextId = 1;
  readonly toasts = signal<Toast[]>([]);

  show(tone: ToastTone, message: string): void {
    const id = this.nextId++;
    this.toasts.update((toasts) => [...toasts.slice(-3), { id, tone, message }]);
    setTimeout(() => {
      this.dismiss(id);
    }, ToastStore.visibleMilliseconds);
  }

  dismiss(id: number): void {
    this.toasts.update((toasts) => toasts.filter((toast) => toast.id !== id));
  }
}
