import { ThemeStore } from './core/preferences/themeStore';
import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { HotkeyRegistry } from './core/hotkeys/hotkeyRegistry';
import { SessionStore } from './core/session/sessionStore';
import { LoadingIndicator } from './design/loadingIndicator/loadingIndicator';
import { ToastOutlet } from './design/toast/toastOutlet';
import { CommandPaletteLauncher } from './shell/commandPaletteLauncher';

@Component({
  selector: 'crisol-root',
  imports: [LoadingIndicator, RouterOutlet, ToastOutlet],
  template: `<router-outlet /><crisol-toast-outlet /><crisol-loading-indicator />`,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class App {
  constructor() {
    const sessionStore = inject(SessionStore);
    inject(ThemeStore);
    const paletteLauncher = inject(CommandPaletteLauncher);
    // Ctrl K: the command palette, once signed in.
    inject(HotkeyRegistry).register('k', () => {
      if (sessionStore.user()) {
        paletteLauncher.open();
      }
    });
  }
}
