import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { QueryClient } from '@tanstack/angular-query';
import { SimulationStore } from '../core/session/simulationStore';
import { Button } from '../design/button/button';
import { Icon } from '../design/icon/icon';

/** Shown while the application is seen as another user: who, and the way back. Nothing is saved meanwhile. */
@Component({
  selector: 'crisol-simulation-banner',
  imports: [Button, Icon, TranslocoPipe],
  template: `
    @if (simulation.user(); as user) {
      <div class="flex items-center gap-2 bg-warning-soft px-4 py-1.5 text-base text-warning" role="status">
        <crisol-icon name="eye" [size]="16" />
        <span class="min-w-0 flex-1 truncate">{{ 'simulation.active' | transloco: { name: user.name } }}</span>
        <button crisol-button type="button" variant="secondary" (click)="stop()">
          {{ 'simulation.stop' | transloco }}
        </button>
      </div>
    }
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SimulationBanner {
  protected readonly simulation = inject(SimulationStore);
  private readonly queryClient = inject(QueryClient);
  private readonly router = inject(Router);

  protected async stop(): Promise<void> {
    this.simulation.stop();
    this.queryClient.clear();
    await this.router.navigateByUrl('/crisol');
  }
}
