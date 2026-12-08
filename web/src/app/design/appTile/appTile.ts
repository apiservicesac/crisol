import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { IconData } from '../../core/registry/iconData';
import { IconGlyph } from '../icon/iconGlyph';
import { LayoutGrid } from 'lucide';
import { RegistryTokens } from '../../core/registry/registryTokens';

export type AppTileSize = 'tile' | 'module' | 'chip' | 'glyph' | 'xs';

/**
 * App icon: the app's glyph in its color, as root menus describe it. `tile` is the home's 70 pixel tile with 8 pixel
 * corners and a soft layered shadow; `chip` a 28 pixel hairline square (the activity menu); `glyph` the navbar's 20
 * pixel glyph alone, `module` a 30 pixel one (an app card's) and `xs` a 16 pixel one. At night the glyph is lightened.
 */
@Component({
  selector: 'crisol-app-tile',
  imports: [IconGlyph],
  template: `<svg crisol-icon-glyph [class]="glyphClasses()" [data]="glyph()" [strokeWidth]="strokeWidth()"></svg>`,
  host: {
    '[class]': 'classes()',
    '[style.--tile]': 'tileColor()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppTile {
  private static readonly sizeClasses: Record<AppTileSize, string> = {
    tile: 'size-17.5 rounded-lg bg-surface shadow-app transition-[box-shadow,transform] duration-100 ease-in',
    module: 'size-7.5',
    chip: 'size-7 rounded-md bg-surface shadow-[inset_0_0_0_1px_var(--color-line)]',
    glyph: 'size-5.5',
    xs: 'size-4',
  };
  private static readonly glyphClasses: Record<AppTileSize, string> = {
    tile: 'size-8.5 dark:text-[color-mix(in_srgb,var(--tile)_62%,var(--color-on-accent))]',
    module: 'size-7.5 dark:text-[color-mix(in_srgb,var(--tile)_55%,var(--color-on-accent))]',
    chip: 'size-4 dark:text-[color-mix(in_srgb,var(--tile)_62%,var(--color-on-accent))]',
    glyph: 'size-5 dark:brightness-145 dark:saturate-90',
    xs: 'size-4 dark:brightness-145 dark:saturate-90',
  };
  private static readonly strokeWidths: Record<AppTileSize, number> = {
    tile: 1.5,
    module: 1.5,
    chip: 1.6,
    glyph: 1.75,
    xs: 1.6,
  };

  readonly icon = input<string | null | undefined>(null);
  readonly color = input<string | null | undefined>(null);
  readonly size = input<AppTileSize>('tile');

  private static readonly fallbackIcon = LayoutGrid;
  private readonly icons = (inject(RegistryTokens.appIcons, { optional: true }) ?? []).reduce<
    Record<string, IconData | undefined>
  >((icons, registered) => ({ ...icons, ...registered }), {});

  protected readonly glyph = computed(() => this.icons[this.icon() ?? ''] ?? AppTile.fallbackIcon);
  protected readonly tileColor = computed(() => this.color() ?? 'var(--color-accent)');
  protected readonly strokeWidth = computed(() => AppTile.strokeWidths[this.size()]);
  protected readonly glyphClasses = computed(() => `text-(--tile) ${AppTile.glyphClasses[this.size()]}`);
  protected readonly classes = computed(() => `grid shrink-0 place-items-center ${AppTile.sizeClasses[this.size()]}`);
}
