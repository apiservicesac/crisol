import {
  ChangeDetectionStrategy,
  Component,
  computed,
  inject,
  signal,
  viewChild,
  type ElementRef,
} from '@angular/core';
import { SearchInput } from '../design/searchBox/searchInput';
import { SearchBox } from '../design/searchBox/searchBox';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { SearchText } from '../core/format/searchText';
import { Viewport } from '../core/layout/viewport';
import { AppTile } from '../design/appTile/appTile';
import { EmptyState } from '../design/emptyState/emptyState';
import { Skeleton } from '../design/skeleton/skeleton';
import { MenuStore } from '../core/menus/menuStore';

/** Home grid of apps. Typing anywhere on the page starts a search over apps and their menus. */
@Component({
  selector: 'crisol-app-launcher',
  imports: [SearchInput, SearchBox, AppTile, EmptyState, RouterLink, Skeleton, TranslocoPipe],
  templateUrl: './appLauncher.html',
  host: { class: 'block', '(document:keydown)': 'focusSearchOnTyping($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppLauncher {
  protected readonly menuStore = inject(MenuStore);
  protected readonly viewport = inject(Viewport);
  private readonly router = inject(Router);
  private readonly searchInput = viewChild.required<ElementRef<HTMLInputElement>>('searchInput');

  protected readonly query = signal('');
  protected readonly apps = computed(() =>
    this.menuStore.apps().filter((app) => SearchText.matchesSearch(app.name, this.query())),
  );
  protected readonly menuMatches = computed(() =>
    this.menuStore
      .destinations()
      .filter(
        (destination) =>
          destination.path !== '' && SearchText.matchesSearch(`${destination.path} ${destination.label}`, this.query()),
      )
      .slice(0, 8),
  );

  protected updateQuery(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.query.set(event.target.value);
    }
  }

  protected openFirst(): void {
    const firstApp = this.apps()[0];
    const url = firstApp ? this.menuStore.appUrl(firstApp) : this.menuMatches()[0]?.url;
    if (url) {
      void this.router.navigateByUrl(url);
    }
  }

  protected focusSearchOnTyping(event: KeyboardEvent): void {
    const input = this.searchInput().nativeElement;
    const typing = event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey;
    if (typing && document.activeElement !== input && !(document.activeElement instanceof HTMLInputElement)) {
      input.focus();
    }
  }
}
