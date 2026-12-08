import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { FieldWidgetName } from '../../core/registry/fieldWidgetName';
import { StableColor } from '../../core/format/stableColor';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { AppTile } from '../../design/appTile/appTile';
import { Badge } from '../../design/badge/badge';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import { KanbanCard } from './kanbanCard';

/**
 * The card of an app (an `o_modules_kanban` arch, the Apps): the app's icon on a 64 pixel tile in a tint of its
 * color (`widget="app_icon"`), its name, the technical name in monospace (`class="font-monospace"`), the summary on
 * two lines, the footer's buttons under it and its state badge at the bottom right; footer buttons marked
 * `dropdown-item` (Upgrade, Uninstall) go to the ⋮ menu at the top right.
 */
@Component({
  selector: 'crisol-app-card',
  imports: [AppTile, Badge, Button, Icon, MenuItem, MenuPanel, MenuTrigger],
  templateUrl: './appCard.html',
  host: {
    class:
      'relative grid grid-cols-[64px_minmax(0,1fr)] items-start gap-x-3.5 rounded-lg border border-line bg-surface p-3.5 ' +
      'transition-[border-color,box-shadow] duration-150 ease-out hover:border-line-strong hover:shadow-float',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppCard extends KanbanCard {
  private static readonly menuClass = 'dropdown-item';

  /** The app's icon: the value of the card's `app_icon` field. */
  protected readonly appIcon = computed(() => {
    const field = this.fields().find((cardField) => cardField.widget === FieldWidgetName.AppIcon);
    const value = field ? this.record()[field.name] : null;
    return typeof value === 'string' ? value : null;
  });
  protected readonly appColor = computed(() => StableColor.stableColor(this.title()));
  /** The lines under the title, each with the arch's classes: monospace in the accent, or grey text. */
  protected readonly appLines = computed(() =>
    this.lines().map((line) => {
      const node = this.shownFields().find((cardField) => cardField.name === line.name)?.node;
      const reader = node ? new ArchElementReader(node) : null;
      return { ...line, monospace: reader?.hasClass('font-monospace') ?? false };
    }),
  );
  protected readonly footerButtons = computed(() => this.visibleButtons().filter((button) => !AppCard.inMenu(button)));
  protected readonly menuButtons = computed(() => this.visibleButtons().filter((button) => AppCard.inMenu(button)));

  protected runFromMenu(index: string | undefined): void {
    const button = this.menuButtons()[Number(index)];
    if (button) {
      void this.press(button);
    }
  }

  private static inMenu(button: ArchElement): boolean {
    return new ArchElementReader(button).hasClass(AppCard.menuClass);
  }
}
