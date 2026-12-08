import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import type { MenuItem } from '../core/api/types/menuItem';
import { AppTile } from '../design/appTile/appTile';
import { Icon } from '../design/icon/icon';

/**
 * The navbar's first entry, back to the apps menu: the app's glyph and name; under the pointer the glyph turns away
 * and a «<» slides in while the name steps left. Outside an app only the «<» shows.
 */
@Component({
  selector: 'crisol-app-toggle',
  imports: [AppTile, Icon, RouterLink, TranslocoPipe],
  template: `
    <a
      routerLink="/crisol"
      class="group/toggle flex h-7.5 items-center gap-2 rounded-md pr-2.5 pl-1.5 whitespace-nowrap text-ink
        transition-colors duration-120 ease-out hover:bg-hover"
      [attr.aria-label]="'shell.backToApps' | transloco"
      [attr.title]="'shell.mainMenu' | transloco"
    >
      <span class="relative size-5.5 shrink-0 perspective-[200px]">
        @if (app(); as currentApp) {
          <span
            class="absolute inset-0 grid place-items-center transition-[transform,opacity] duration-200 ease-out
              group-hover/toggle:-rotate-y-90 group-hover/toggle:opacity-0"
          >
            <crisol-app-tile size="glyph" [icon]="currentApp.icon" [color]="currentApp.color" />
          </span>
        }
        <span
          class="absolute inset-0 grid place-items-center"
          [class]="
            app()
              ? 'translate-x-1.5 opacity-0 transition-[transform,opacity] duration-150 ease-out group-hover/toggle:translate-x-0 group-hover/toggle:opacity-100 group-hover/toggle:duration-350'
              : ''
          "
        >
          <crisol-icon name="chevronLeft" [size]="18" [strokeWidth]="1.75" />
        </span>
      </span>
      @if (app(); as currentApp) {
        <span
          class="text-lg font-medium tracking-[-0.01em] transition-transform duration-300 ease-out
            group-hover/toggle:-translate-x-1"
          >{{ currentApp.name }}</span
        >
      }
    </a>
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppToggle {
  readonly app = input<MenuItem | null>(null);
}
