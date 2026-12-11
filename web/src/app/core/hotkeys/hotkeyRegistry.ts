import { DOCUMENT } from '@angular/common';
import { DestroyRef, Injectable, inject } from '@angular/core';
import { Dialog } from '@angular/cdk/dialog';

interface HotkeyBinding {
  handler: () => void;
  whileDialogOpen: boolean;
}

@Injectable({ providedIn: 'root' })
export class HotkeyRegistry {
  private readonly dialog = inject(Dialog);
  private readonly bindings = new Map<string, HotkeyBinding[]>();

  constructor() {
    inject(DOCUMENT).addEventListener('keydown', (event) => {
      this.handle(event);
    });
  }

  register(key: string, handler: () => void, options: { whileDialogOpen?: boolean } = {}): void {
    const binding: HotkeyBinding = { handler, whileDialogOpen: options.whileDialogOpen ?? false };
    const name = key.toLowerCase();
    this.bindings.set(name, [...(this.bindings.get(name) ?? []), binding]);
    inject(DestroyRef).onDestroy(() => {
      this.bindings.set(
        name,
        (this.bindings.get(name) ?? []).filter((candidate) => candidate !== binding),
      );
    });
  }

  private handle(event: KeyboardEvent): void {
    if (!(event.ctrlKey || event.metaKey)) {
      return;
    }
    const binding = this.bindings.get(event.key.toLowerCase())?.at(-1);
    if (binding && (binding.whileDialogOpen || this.dialog.openDialogs.length === 0)) {
      event.preventDefault();
      binding.handler();
    }
  }
}
