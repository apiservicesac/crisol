import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { IconData } from '../../core/registry/iconData';
import { IconGlyph } from '../icon/iconGlyph';
import { LayoutGrid } from 'lucide';
import { RegistryTokens } from '../../core/registry/registryTokens';

export type AppTileSize = 'lg' | 'md' | 'sm' | 'xs';

/**
 * App icon: the app's glyph in its color, as root menus describe it. On the home (`lg`, `md`) it sits on Odoo 20's
 * app tile, a view-colored square with 8 px corners and a soft layered shadow; in the navbar and lists (`sm`, `xs`)
 * the glyph stands alone, as Odoo's app images do.
 */
@Component({
  selector: 'crisol-app-tile',
  imports: [IconGlyph],
  template: `<svg crisol-icon-glyph class="size-full text-(--tile)" [data]="glyph()"></svg>`,
  host: {
    '[class]': 'classes()',
    '[style.--tile]': 'tileColor()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppTile {
  private static readonly sizeClasses: Record<AppTileSize, string> = {
    lg: 'size-17.5 rounded-lg bg-surface p-4.5 shadow-app',
    md: 'size-15 rounded-lg bg-surface p-4 shadow-app',
    sm: 'size-6.5',
    xs: 'size-5',
  };

  readonly icon = input<string | null | undefined>(null);
  readonly color = input<string | null | undefined>(null);
  readonly size = input<AppTileSize>('lg');

  private static readonly fallbackIcon = LayoutGrid;
  private readonly icons = (inject(RegistryTokens.appIcons, { optional: true }) ?? []).reduce<
    Record<string, IconData | undefined>
  >((icons, registered) => ({ ...icons, ...registered }), {});

  protected readonly glyph = computed(() => this.icons[this.icon() ?? ''] ?? AppTile.fallbackIcon);
  protected readonly tileColor = computed(() => this.color() ?? 'var(--color-accent)');
  protected readonly classes = computed(() => `grid shrink-0 place-items-center ${AppTile.sizeClasses[this.size()]}`);
}
