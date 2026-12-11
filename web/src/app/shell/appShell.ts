import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { MenuItem } from '../core/api/types/menuItem';
import { Navbar } from './navbar';
import { SimulationBanner } from './simulationBanner';

@Component({
  selector: 'crisol-app-shell',
  imports: [Navbar, SimulationBanner],
  template: `
    <crisol-simulation-banner />
    <crisol-navbar [app]="app()" />
    <main class="flex min-h-0 flex-1 flex-col"><ng-content /></main>
  `,
  host: { class: 'flex h-dvh flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppShell {
  readonly app = input<MenuItem | null>(null);
}
