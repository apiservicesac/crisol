import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { Router } from '@angular/router';
import { MenuHeading } from '../design/menu/menuHeading';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import type { NavigationSection } from '../core/menus/navigationEntry';

@Component({
  selector: 'crisol-navbar-dropdown',
  imports: [MenuHeading, MenuItem, MenuPanel, MenuTrigger],
  template: `
    <button
      type="button"
      ngMenuTrigger
      #trigger="ngMenuTrigger"
      class="flex h-6.5 items-center rounded-md border border-transparent px-2 whitespace-nowrap hover:bg-sunken"
      [class.border-accent]="trigger.expanded()"
      [class.bg-accent-soft]="trigger.expanded()"
      [menu]="panel.menu"
    >
      {{ label() }}
    </button>
    <crisol-menu-panel #panel width="w-70" (itemSelected)="open($event)">
      @for (section of sections(); track $index) {
        @if (section.heading; as heading) {
          <crisol-menu-heading>{{ heading }}</crisol-menu-heading>
        }
        @for (link of section.links; track link.url) {
          <crisol-menu-item [value]="link.url">{{ link.label }}</crisol-menu-item>
        }
      }
    </crisol-menu-panel>
  `,
  host: { class: 'relative' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NavbarDropdown {
  private readonly router = inject(Router);
  readonly label = input.required<string>();
  readonly sections = input.required<NavigationSection[]>();

  protected open(url: string | undefined): void {
    if (url) {
      void this.router.navigateByUrl(url);
    }
  }
}
