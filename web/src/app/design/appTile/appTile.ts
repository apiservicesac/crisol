import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { IconData } from '../../core/registry/iconData';
import { IconGlyph } from '../icon/iconGlyph';
import { LayoutGrid } from 'lucide';
import { RegistryTokens } from '../../core/registry/registryTokens';

export type AppTileSize = 'lg' | 'md' | 'sm' | 'xs';

/** App icon: a Lucide glyph in white on the app color, as root menus describe it. */
@Component({
  selector: 'crisol-app-tile',
  imports: [IconGlyph],
  template: `<svg crisol-icon-glyph class="size-[46%] text-on-accent" [data]="glyph()"></svg>`,
  host: {
    '[class]': 'classes()',
    '[style.--tile]': 'tileColor()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppTile {
  private static readonly sizeClasses: Record<AppTileSize, string> = {
    lg: 'size-17 rounded-tile-lg app-tile',
    md: 'size-15 rounded-tile app-tile',
    sm: 'size-6.5 rounded-sm app-tile-flat',
    xs: 'size-6 rounded-sm app-tile-flat',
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
