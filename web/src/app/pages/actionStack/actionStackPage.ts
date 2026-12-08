import {
  ChangeDetectionStrategy,
  Component,
  computed,
  effect,
  inject,
  input,
  untracked,
  viewChildren,
} from '@angular/core';
import { ActionPage } from '../action/actionPage';
import { HomePage } from '../home/homePage';
import { NotFoundPage } from '../notFound/notFoundPage';
import { ListSkeleton } from '../../views/list/listSkeleton';
import { FormView } from '../../views/form/formView';
import type { LeaveConfirmation } from '../../views/form/host/unsavedChangesGuard';
import { SettingsFormView } from '../../views/settings/settingsFormView';
import { ActionService } from '../../core/actions/actionService';
import { DialogActionPage } from '../dialogAction/dialogActionPage';
import { AppShell } from '../../shell/appShell';
import { MenuStore } from '../../core/menus/menuStore';
import { ActionResolver } from '../../core/router/actionResolver';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ScreenSwitch } from './screenSwitch';
import type { StackScreen, StackScreenKind } from './stackScreen';

/**
 * Every URL under `/crisol`: the apps without a stack, else the breadcrumb stack of the URL, its top entry shown as a
 * list or kanban, a form or the settings of a form-only action, inside the app the action belongs to. Anything outside
 * the grammar is not found. The screen shown stays while the next one loads out of sight (`ScreenSwitch`), so a new
 * screen appears complete; only a first load with nothing to show draws a skeleton.
 */
@Component({
  selector: 'crisol-action-stack-page',
  imports: [ActionPage, AppShell, DialogActionPage, FormView, HomePage, ListSkeleton, NotFoundPage, SettingsFormView],
  template: `
    @if (!screenSwitch.shown()) {
      <crisol-app-shell><crisol-list-skeleton class="m-4" /></crisol-app-shell>
    }
    @for (screen of screenSwitch.screens(); track screen.key) {
      @let shown = screen.key === screenSwitch.shown()?.key;
      <div [class]="shown ? 'contents' : 'hidden'" [attr.data-screen]="shown ? 'shown' : 'loading'">
        @switch (screen.kind) {
          @case ('home') {
            <crisol-home-page />
          }
          @case ('notFound') {
            <crisol-not-found-page />
          }
          @case ('dialog') {
            <crisol-dialog-action-page [trail]="screen.trail" />
          }
          @default {
            <crisol-app-shell [app]="appOf(screen.trail)">
              @switch (screen.kind) {
                @case ('settings') {
                  <crisol-settings-form-view [trail]="screen.trail" (screenReady)="screenSwitch.ready(screen.key)" />
                }
                @case ('form') {
                  <crisol-form-view [trail]="screen.trail" (screenReady)="screenSwitch.ready(screen.key)" />
                }
                @default {
                  <crisol-action-page [trail]="screen.trail" (screenReady)="screenSwitch.ready(screen.key)" />
                }
              }
            </crisol-app-shell>
          }
        }
      </div>
    }
  `,
  providers: [ScreenSwitch],
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActionStackPage implements LeaveConfirmation {
  private readonly menuStore = inject(MenuStore);
  private readonly resolver = inject(ActionResolver);
  private readonly crisolUrl = inject(CrisolUrl);
  protected readonly screenSwitch = inject(ScreenSwitch);

  /** The URL after `/crisol/`, set by `actionStackMatcher`; empty for the apps. */
  readonly stack = input.required<string>();

  private readonly formViews = viewChildren(FormView);
  private readonly settingsViews = viewChildren(SettingsFormView);

  /** The screen the URL asks for; null until the actions are known. */
  private readonly requested = computed<StackScreen | null>(() => {
    const key = this.stack();
    if (key === '') {
      return { key, kind: 'home', trail: [] };
    }
    const stack = this.crisolUrl.parseSegments(key.split('/'));
    if (stack === null || stack.length === 0) {
      return { key, kind: 'notFound', trail: [] };
    }
    if (this.resolver.isPending()) {
      return null;
    }
    const trail = this.resolver.resolve(stack);
    return trail ? { key, kind: ActionStackPage.kindOf(trail), trail } : { key, kind: 'notFound', trail: [] };
  });

  constructor() {
    effect(() => {
      const requested = this.requested();
      if (requested) {
        untracked(() => {
          this.screenSwitch.request(requested);
        });
      }
    });
  }

  /** Every form or settings screen drawn agrees to leave, asked one after the other. */
  async canLeave(): Promise<boolean> {
    for (const view of [...this.formViews(), ...this.settingsViews()]) {
      if (!(await view.canLeave())) {
        return false;
      }
    }
    return true;
  }

  /** The app of the deepest action that has a menu, as the action shows which app it belongs to. */
  protected appOf(trail: readonly ResolvedStackEntry[]) {
    for (const entry of [...trail].reverse()) {
      const app = this.menuStore.appOfAction(entry.action.id);
      if (app) {
        return app;
      }
    }
    return null;
  }

  /**
   * A record shows its form; an action that opens in a dialog (`target: new`) opens over the screen shown; an action
   * that only has a form shows the settings of its model; any other action its records.
   */
  private static kindOf(trail: readonly ResolvedStackEntry[]): StackScreenKind {
    const top = trail.at(-1);
    if (top?.resId !== null) {
      return 'form';
    }
    if (top.action.target === ActionService.dialogTarget) {
      return 'dialog';
    }
    const modes = top.action.view_modes;
    return modes.length === 1 && modes[0] === 'form' ? 'settings' : 'collection';
  }
}
