import { Injectable, computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { MenuApi } from '../api/menuApi';
import type { MenuItem, WindowAction } from '../api/types/menuItem';
import type { MenuDestination, NavigationEntry, NavigationLink, NavigationSection } from './navigationEntry';
import { ActionStack } from '../router/actionStack';
import { CrisolUrl } from '../router/crisolUrl';

/** The menu tree of the session and everything derived from it: apps, navbar entries and URLs. */
@Injectable({ providedIn: 'root' })
export class MenuStore {
  private readonly menuApi = inject(MenuApi);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly menus = injectQuery(() => this.menuApi.menusQuery());

  readonly isPending = computed(() => this.menus.isPending());
  readonly error = computed(() => this.menus.error());
  readonly apps = computed(() => this.menus.data() ?? []);

  readonly destinations = computed<MenuDestination[]>(() =>
    this.apps().flatMap((app) => [
      { label: app.name, path: '', url: this.appUrl(app), icon: app.icon ?? null, color: app.color ?? null },
      ...this.leaves(app).map((leaf) => ({
        label: leaf.menu.name,
        path: [app.name, ...leaf.parents].join(' / '),
        url: this.actionUrl(leaf.action),
        icon: app.icon ?? null,
        color: app.color ?? null,
      })),
    ]),
  );

  /** The app a window action belongs to: the root menu above a menu that opens it. */
  appOfAction(actionId: number): MenuItem | null {
    return this.apps().find((app) => this.leaves(app).some((leaf) => leaf.action.id === actionId)) ?? null;
  }

  /** The first app with an action on the model (an activity's app in the systray), null without one. */
  appOfModel(model: string): MenuItem | null {
    return this.apps().find((app) => this.leaves(app).some((leaf) => leaf.action.model === model)) ?? null;
  }

  appUrl(app: MenuItem): string {
    const first = this.leaves(app)[0];
    return first ? this.actionUrl(first.action) : CrisolUrl.root;
  }

  actionUrl(action: WindowAction): string {
    return this.crisolUrl.serialize(this.actionStack.of(action.path));
  }

  /** Navbar entries of an app: leaves are links, submenus are dropdowns with one section per nested submenu. */
  navigation(app: MenuItem): NavigationEntry[] {
    const entries: NavigationEntry[] = [];
    for (const child of app.children) {
      if (child.children.length === 0) {
        if (child.action) {
          entries.push({ kind: 'link', label: child.name, url: this.actionUrl(child.action) });
        }
        continue;
      }
      const sections = this.sections(child);
      if (sections.length > 0) {
        entries.push({ kind: 'dropdown', label: child.name, sections });
      }
    }
    return entries;
  }

  /** A submenu's dropdown in the menus' order: its leaves, and each nested submenu as a section under its name. */
  private sections(submenu: MenuItem): NavigationSection[] {
    const sections: NavigationSection[] = [];
    for (const child of submenu.children) {
      if (child.children.length > 0) {
        const links = this.leaves(child).map((leaf) => ({ label: leaf.menu.name, url: this.actionUrl(leaf.action) }));
        if (links.length > 0) {
          sections.push({ heading: child.name, links });
        }
      } else if (child.action) {
        const link: NavigationLink = { label: child.name, url: this.actionUrl(child.action) };
        const last = sections.at(-1);
        if (last?.heading === null) {
          last.links.push(link);
        } else {
          sections.push({ heading: null, links: [link] });
        }
      }
    }
    return sections;
  }

  private leaves(
    menu: MenuItem,
    parents: string[] = [],
  ): { menu: MenuItem; action: WindowAction; parents: string[] }[] {
    return menu.children.flatMap((child) => {
      const own = child.action ? [{ menu: child, action: child.action, parents }] : [];
      return [...own, ...this.leaves(child, child.children.length > 0 ? [...parents, child.name] : parents)];
    });
  }
}
