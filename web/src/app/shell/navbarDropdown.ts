import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { Router } from '@angular/router';
import { MenuHeading } from '../design/menu/menuHeading';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import { MenuSeparator } from '../design/menu/menuSeparator';
import type { NavigationSection } from '../core/menus/navigationEntry';

/** A navbar menu with submenus: its leaves, and a section under a heading for each submenu, a hairline before it. */
@Component({
  selector: 'crisol-navbar-dropdown',
  imports: [MenuHeading, MenuItem, MenuPanel, MenuSeparator, MenuTrigger],
  template: `
    <button
      type="button"
      ngMenuTrigger
      #trigger="ngMenuTrigger"
      class="flex h-7.5 items-center rounded-md px-2.25 whitespace-nowrap text-ink transition-colors duration-120"
      [class]="trigger.expanded() ? 'bg-hover-strong' : 'hover:bg-hover'"
      [menu]="panel.menu"
    >
      {{ label() }}
    </button>
    <crisol-menu-panel #panel width="min-w-55" [tall]="linkCount() > 8" (itemSelected)="open($event)">
      @for (section of sections(); track $index) {
        @if (section.heading; as heading) {
          @if (!$first) {
            <crisol-menu-separator />
          }
          <crisol-menu-heading class="pt-1.5!">{{ heading }}</crisol-menu-heading>
          @for (link of section.links; track link.url) {
            <crisol-menu-item [indented]="true" [value]="link.url">{{ link.label }}</crisol-menu-item>
          }
        } @else {
          @for (link of section.links; track link.url) {
            <crisol-menu-item [value]="link.url">{{ link.label }}</crisol-menu-item>
          }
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
  protected readonly linkCount = computed(() =>
    this.sections().reduce((count, section) => count + section.links.length, 0),
  );

  protected open(url: string | undefined): void {
    if (url) {
      void this.router.navigateByUrl(url);
    }
  }
}
