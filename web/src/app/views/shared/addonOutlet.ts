import { NgComponentOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { AddonComponent } from '../../core/registry/addonComponent';
import type { AddonDefinition } from '../../core/registry/addonDefinition';
import { ScreenLoads } from './screenLoads';

/** Draws the component of a registry entry (a systray item, a settings widget, the chatter) once it has loaded. */
@Component({
  selector: 'crisol-addon-outlet',
  imports: [NgComponentOutlet],
  template: `<ng-container *ngComponentOutlet="component(); inputs: inputs()" />`,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AddonOutlet {
  readonly definition = input.required<AddonDefinition>();
  readonly inputs = input<Record<string, unknown>>({});

  private readonly loaded = new AddonComponent(this.definition);
  protected readonly component = this.loaded.component;

  constructor() {
    ScreenLoads.holdWhile(this.loaded.loading);
  }
}
