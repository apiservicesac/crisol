import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { MenuStore } from '../../../core/menus/menuStore';
import { AppLauncher } from '../../../shell/appLauncher';
import { Navbar } from '../../../shell/navbar';
import { Systray } from '../../../shell/systray';
import { CatalogScreen } from '../catalogScreen';
import { CatalogSection } from '../catalogSection';

/**
 * The shell with the session's real menus (outside the sample backend): the navbar of an app with its menus and
 * systray (activities, inbox, user menu), and the home screen's app grid.
 */
@Component({
  selector: 'crisol-shell-section',
  imports: [AppLauncher, CatalogScreen, CatalogSection, Navbar, Systray],
  template: `
    <crisol-catalog-section sectionId="shell">
      <crisol-catalog-screen label="navbar" height="md">
        <crisol-navbar [app]="app()" />
        <div class="flex-1"></div>
      </crisol-catalog-screen>
      <crisol-catalog-screen label="home" height="xl">
        <div class="home-backdrop flex-1 overflow-auto">
          <header class="flex h-12 items-center gap-1 pr-3 pl-2"><crisol-systray /></header>
          <crisol-app-launcher />
        </div>
      </crisol-catalog-screen>
    </crisol-catalog-section>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ShellSection {
  private readonly menuStore = inject(MenuStore);
  /** Settings, whose menus are the deepest of a fresh database; the first app otherwise. */
  protected readonly app = computed(() => {
    const apps = this.menuStore.apps();
    return apps.find((app) => app.children.length > 1) ?? apps[0] ?? null;
  });
}
