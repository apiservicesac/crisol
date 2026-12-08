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
  templateUrl: './mobileMenu.html',
  host: { class: 'fixed inset-0 z-40 flex', '(keydown.escape)': 'closed.emit()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MobileMenu {
  readonly app = input<MenuItem | null>(null);
  readonly entries = input.required<NavigationEntry[]>();
  readonly closed = output();
}
