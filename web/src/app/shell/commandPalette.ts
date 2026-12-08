import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { SearchInput } from '../design/searchBox/searchInput';
import { SearchBox } from '../design/searchBox/searchBox';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { SearchText } from '../core/format/searchText';
import { AppTile } from '../design/appTile/appTile';
import { MenuStore } from '../core/menus/menuStore';
import type { MenuDestination } from '../core/menus/navigationEntry';

/** Ctrl K: jump to any app or menu by name. */
@Component({
  selector: 'crisol-command-palette',
  imports: [SearchInput, SearchBox, AppTile, TranslocoPipe],
  templateUrl: './commandPalette.html',
  host: { class: 'block w-[min(94vw,600px)] overflow-hidden rounded-lg bg-surface shadow-overlay' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandPalette {
  private readonly menuStore = inject(MenuStore);
  private readonly router = inject(Router);
  private readonly dialogRef = inject(DialogRef);

  protected readonly query = signal(inject<string | null>(DIALOG_DATA, { optional: true }) ?? '');
  protected readonly activeIndex = signal(0);
  protected readonly results = computed(() =>
    this.menuStore
      .destinations()
      .filter((destination) => SearchText.matchesSearch(`${destination.path} ${destination.label}`, this.query()))
      .slice(0, 12),
  );
  protected readonly activeOptionId = computed(() =>
    this.results().length > 0 ? `command-palette-option-${this.activeIndex()}` : null,
  );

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
    const count = this.results().length;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      this.activeIndex.update((index) => (count === 0 ? 0 : (index + step + count) % count));
    } else if (event.key === 'Enter') {
      const destination = this.results()[this.activeIndex()];
      if (destination) {
        this.open(destination);
      }
    }
  }

  protected open(destination: MenuDestination): void {
    this.dialogRef.close();
    void this.router.navigateByUrl(destination.url);
  }
}
