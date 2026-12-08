import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { CdkTrapFocus } from '@angular/cdk/a11y';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import type { MenuItem } from '../core/api/types/menuItem';
import { Icon } from '../design/icon/icon';
import { IconButton } from '../design/iconButton/iconButton';
import type { NavigationEntry } from '../core/menus/navigationEntry';

/** Phone drawer with the menus the desktop navbar shows as links and dropdowns. */
@Component({
  selector: 'crisol-mobile-menu',
  imports: [CdkTrapFocus, Icon, IconButton, RouterLink, TranslocoPipe],
  template: `
    <button
      type="button"
      class="absolute inset-0 bg-overlay"
      tabindex="-1"
      [attr.aria-label]="'shell.closeMenu' | transloco"
      (click)="closed.emit()"
    ></button>
    <div
      class="relative flex h-full w-[min(84vw,320px)] flex-col overflow-y-auto bg-surface p-3 shadow-overlay"
      role="dialog"
      aria-modal="true"
      cdkTrapFocus
      [cdkTrapFocusAutoCapture]="true"
      [attr.aria-label]="'shell.mainMenu' | transloco"
    >
      <div class="mb-2 flex items-center gap-2">
        @if (app(); as currentApp) {
          <span class="text-xl font-semibold">{{ currentApp.name }}</span>
        }
        <button
          crisol-icon-button
          type="button"
          icon="close"
          variant="ghost"
          class="ml-auto"
          [label]="'shell.closeMenu' | transloco"
          (click)="closed.emit()"
        ></button>
      </div>
      <a
        routerLink="/crisol"
        class="flex h-11 items-center gap-2.5 rounded-lg px-2.5 font-medium hover:bg-sunken"
        (click)="closed.emit()"
      >
        <crisol-icon name="apps" />{{ 'shell.home' | transloco }}
      </a>
      @for (entry of entries(); track entry.label) {
        @if (entry.kind === 'link') {
          <a
            [routerLink]="entry.url"
            class="flex h-11 items-center rounded-lg px-2.5 font-medium hover:bg-sunken"
            (click)="closed.emit()"
          >
            {{ entry.label }}
          </a>
        } @else {
          <p class="px-2.5 pt-3 pb-1 text-xs font-semibold text-subtle">{{ entry.label }}</p>
          @for (section of entry.sections; track $index) {
            @if (section.heading; as heading) {
              <p class="px-2.5 pt-1 text-xs text-subtle">{{ heading }}</p>
            }
            @for (link of section.links; track link.url) {
              <a
                [routerLink]="link.url"
                class="flex h-11 items-center rounded-lg px-2.5 hover:bg-sunken"
                (click)="closed.emit()"
              >
                {{ link.label }}
              </a>
            }
          }
        }
      }
    </div>
  `,
  host: { class: 'fixed inset-0 z-40 flex', '(keydown.escape)': 'closed.emit()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MobileMenu {
  readonly app = input<MenuItem | null>(null);
  readonly entries = input.required<NavigationEntry[]>();
  readonly closed = output();
}
