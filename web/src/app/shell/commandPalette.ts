import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { SearchInput } from '../design/searchBox/searchInput';
import { SearchBox } from '../design/searchBox/searchBox';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { SearchText } from '../core/format/searchText';
import { MenuStore } from '../core/menus/menuStore';
import { UserActions } from './userActions';

/** A row of the palette: an action for the user or a menu by its path. */
interface PaletteEntry {
  label: string;
  run: () => void;
}

/**
 * Ctrl K: the user's actions (My Preferences, Sign out) and every menu by its path, searched as typed; «/» first
 * searches only the menus. The arrows move, Enter runs.
 */
@Component({
  selector: 'crisol-command-palette',
  imports: [SearchInput, SearchBox, TranslocoPipe],
  templateUrl: './commandPalette.html',
  host: {
    class:
      'block w-[min(600px,calc(100vw-32px))] animate-dialog-in overflow-hidden rounded-lg bg-surface shadow-dialog',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandPalette {
  private static readonly menuPrefix = '/';

  private readonly menuStore = inject(MenuStore);
  private readonly router = inject(Router);
  private readonly dialogRef = inject(DialogRef);
  private readonly userActions = inject(UserActions);
  private readonly transloco = inject(TranslocoService);

  protected readonly query = signal(inject<string | null>(DIALOG_DATA, { optional: true }) ?? '');
  protected readonly activeIndex = signal(0);
  private readonly actions = computed<PaletteEntry[]>(() => [
    { label: this.transloco.translate('shell.preferences'), run: () => void this.userActions.openPreferences() },
    { label: this.transloco.translate('shell.logout'), run: () => void this.userActions.logout() },
  ]);
  private readonly menus = computed<PaletteEntry[]>(() =>
    this.menuStore.destinations().map((destination) => ({
      label: destination.path ? `${destination.path} / ${destination.label}` : destination.label,
      run: () => void this.router.navigateByUrl(destination.url),
    })),
  );
  protected readonly groups = computed(() => {
    const query = this.query();
    const onlyMenus = query.startsWith(CommandPalette.menuPrefix);
    const text = onlyMenus ? query.slice(CommandPalette.menuPrefix.length) : query;
    const groups = [
      { key: 'actions', entries: onlyMenus ? [] : this.actions() },
      { key: 'menus', entries: this.menus() },
    ];
    return groups
      .map((group) => ({
        ...group,
        entries: group.entries.filter((entry) => SearchText.matchesSearch(entry.label, text)),
      }))
      .filter((group) => group.entries.length > 0);
  });
  private readonly flat = computed(() => this.groups().flatMap((group) => group.entries));
  protected readonly activeOptionId = computed(() =>
    this.flat().length > 0 ? `command-palette-option-${this.activeIndex()}` : null,
  );

  /** The row's number across the groups. */
  protected indexOf(entry: PaletteEntry): number {
    return this.flat().indexOf(entry);
  }

  /** Typing goes on after the text the palette opened with. */
  protected placeCaretAtEnd(event: FocusEvent): void {
    if (event.target instanceof HTMLInputElement) {
      event.target.setSelectionRange(event.target.value.length, event.target.value.length);
    }
  }

  protected updateQuery(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.query.set(event.target.value);
      this.activeIndex.set(0);
    }
  }

  protected navigate(event: KeyboardEvent): void {
    const count = this.flat().length;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      this.activeIndex.update((index) => (count === 0 ? 0 : (index + step + count) % count));
      document.getElementById(`command-palette-option-${this.activeIndex()}`)?.scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'Enter') {
      const entry = this.flat()[this.activeIndex()];
      if (entry) {
        this.run(entry);
      }
    }
  }

  protected run(entry: PaletteEntry): void {
    this.dialogRef.close();
    entry.run();
  }
}
