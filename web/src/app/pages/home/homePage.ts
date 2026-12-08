import { ChangeDetectionStrategy, Component } from '@angular/core';
import { AppLauncher } from '../../shell/appLauncher';
import { Systray } from '../../shell/systray';

/** Home: the app launcher over Odoo 20's dot grid. */
@Component({
  selector: 'crisol-home-page',
  imports: [AppLauncher, Systray],
  template: `
    <header class="flex h-13 items-center gap-1 px-3.5 md:h-11.5 md:pr-3 md:pl-2">
      <span class="text-lg md:hidden">Crisol</span>
      <crisol-systray />
    </header>
    <main><crisol-app-launcher /></main>
  `,
  host: { class: 'block min-h-dvh home-backdrop' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomePage {}
