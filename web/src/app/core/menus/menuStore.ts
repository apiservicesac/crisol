import { Injectable, computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { MenuApi } from '../api/menuApi';
import type { MenuItem, WindowAction } from '../api/types/menuItem';
import type { MenuDestination, NavigationEntry, NavigationLink, NavigationSection } from './navigationEntry';
import { ActionStack } from '../router/actionStack';
import { CrisolUrl } from '../router/crisolUrl';

@Injectable({ providedIn: 'root' })
export class MenuStore {
  private readonly menuApi = inject(MenuApi);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly navigationData = injectQuery(() => this.menuApi.navigationQuery());

  readonly isPending = computed(() => this.navigationData.isPending());
  readonly error = computed(() => this.navigationData.error());
  readonly apps = computed(() => this.navigationData.data()?.menus ?? []);
  readonly appActions = computed(() => this.apps().flatMap((app) => this.leaves(app)[0]?.action ?? []));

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

  appOfAction(actionId: number): MenuItem | null {
    return this.apps().find((app) => this.leaves(app).some((leaf) => leaf.action.id === actionId)) ?? null;
  }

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
