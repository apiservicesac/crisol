import { Injectable, signal } from '@angular/core';

export type ToastTone = 'success' | 'danger' | 'neutral';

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
    this.toasts.update((toasts) => [...toasts.slice(-2), { id, tone, message }]);
    setTimeout(() => {
      this.dismiss(id);
    }, ToastStore.visibleMilliseconds);
  }

  dismiss(id: number): void {
    this.toasts.update((toasts) => toasts.filter((toast) => toast.id !== id));
  }
}
