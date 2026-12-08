import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import type { MenuItem } from '../core/api/types/menuItem';
import { AppTile } from '../design/appTile/appTile';
import { IconButton } from '../design/iconButton/iconButton';
import { Viewport } from '../core/layout/viewport';
import { MenuStore } from '../core/menus/menuStore';
import { MobileMenu } from './mobileMenu';
import { NavbarDropdown } from './navbarDropdown';
import { Systray } from './systray';

@Component({
  selector: 'crisol-navbar',
  imports: [AppTile, IconButton, MobileMenu, NavbarDropdown, RouterLink, RouterLinkActive, Systray, TranslocoPipe],
  templateUrl: './navbar.html',
  host: { class: 'block shrink-0' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Navbar {
  private readonly menuStore = inject(MenuStore);
  protected readonly viewport = inject(Viewport);
  readonly app = input<MenuItem | null>(null);

  protected readonly mobileMenuOpen = signal(false);
  protected readonly entries = computed(() => {
    const app = this.app();
    return app ? this.menuStore.navigation(app) : [];
  });
  protected readonly appUrl = computed(() => {
    const app = this.app();
    return app ? this.menuStore.appUrl(app) : '/crisol';
  });
}
