import { DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { matchesSearch } from '../core/format/searchText';
import { AppTile } from '../design/appTile/appTile';
import { Icon } from '../design/icon/icon';
import { MenuStore } from '../core/menus/menuStore';
import type { MenuDestination } from '../core/menus/navigationEntry';

/** Ctrl K: jump to any app or menu by name. */
@Component({
  selector: 'crisol-command-palette',
  imports: [AppTile, Icon, TranslocoPipe],
  template: `
    <div class="flex h-13 items-center gap-2.5 border-b border-line px-4">
      <crisol-icon name="search" class="text-muted" />
      <input
        class="min-w-0 flex-1 bg-transparent text-lg outline-none placeholder:text-subtle"
        type="text"
        role="combobox"
        aria-expanded="true"
        aria-controls="command-palette-results"
        autocomplete="off"
        cdkFocusInitial
        [attr.aria-activedescendant]="activeOptionId()"
        [placeholder]="'palette.placeholder' | transloco"
        [value]="query()"
        (input)="updateQuery($event)"
        (keydown)="navigate($event)"
      />
      <kbd class="font-sans text-xs text-subtle">Esc</kbd>
    </div>
    <ul
      id="command-palette-results"
      class="max-h-[50vh] overflow-y-auto p-2"
      role="listbox"
      [attr.aria-label]="'palette.results' | transloco"
    >
      @for (destination of results(); track destination.url; let index = $index) {
        <li
          role="option"
          class="flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2"
          [id]="'command-palette-option-' + index"
          [attr.aria-selected]="index === activeIndex()"
          [class.bg-accent-soft]="index === activeIndex()"
          (mousemove)="activeIndex.set(index)"
          tabindex="-1"
          (click)="open(destination)"
          (keydown.enter)="open(destination)"
        >
          <crisol-app-tile size="xs" [icon]="destination.icon" [color]="destination.color" />
          <span class="font-medium">{{ destination.label }}</span>
          <span class="truncate text-sm text-subtle">{{ destination.path }}</span>
        </li>
      } @empty {
        <li class="px-3 py-6 text-center text-muted">{{ 'palette.noResults' | transloco }}</li>
      }
    </ul>
  `,
  host: { class: 'block w-[min(94vw,600px)] overflow-hidden rounded-2xl bg-surface shadow-overlay' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandPalette {
  private readonly menuStore = inject(MenuStore);
  private readonly router = inject(Router);
  private readonly dialogRef = inject(DialogRef);

  protected readonly query = signal('');
  protected readonly activeIndex = signal(0);
  protected readonly results = computed(() =>
    this.menuStore
      .destinations()
      .filter((destination) => matchesSearch(`${destination.path} ${destination.label}`, this.query()))
      .slice(0, 12),
  );
  protected readonly activeOptionId = computed(() =>
    this.results().length > 0 ? `command-palette-option-${this.activeIndex()}` : null,
  );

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
