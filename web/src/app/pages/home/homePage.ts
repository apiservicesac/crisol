import { ChangeDetectionStrategy, Component } from '@angular/core';
import { AppLauncher } from '../../shell/appLauncher';
import { Systray } from '../../shell/systray';

/** The apps menu over the dot grid, under a navbar with only the systray. */
@Component({
  selector: 'crisol-home-page',
  imports: [AppLauncher, Systray],
  template: `
    <header class="relative z-20 flex h-nav items-center pr-3 pl-2"><crisol-systray /></header>
    <main><crisol-app-launcher /></main>
  `,
  host: { class: 'block min-h-dvh home-backdrop' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomePage {}
