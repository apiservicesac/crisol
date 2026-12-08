import { NgComponentOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import type { AddonDefinition } from '../../core/registry/addonDefinition';
import { InstalledAddons } from '../../core/registry/installedAddons';

/** Draws the component of a registry entry (a systray item, a settings widget, the chatter) once it has loaded. */
@Component({
  selector: 'crisol-addon-outlet',
  imports: [NgComponentOutlet],
  template: `<ng-container *ngComponentOutlet="component(); inputs: inputs()" />`,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AddonOutlet {
  private readonly addons = inject(InstalledAddons);

  readonly definition = input.required<AddonDefinition>();
  readonly inputs = input<Record<string, unknown>>({});

  private readonly loaded = resource({
    params: () => this.definition(),
    loader: ({ params }) => this.addons.load(params),
  });
  protected readonly component = computed(() => (this.loaded.hasValue() ? this.loaded.value() : null));
}
