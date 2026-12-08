import {
  ChangeDetectionStrategy,
  Component,
  type ElementRef,
  computed,
  effect,
  inject,
  signal,
  viewChild,
} from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { SearchText } from '../core/format/searchText';
import { Viewport } from '../core/layout/viewport';
import { MenuStore } from '../core/menus/menuStore';
import { AppTile } from '../design/appTile/appTile';
import { DialogService } from '../design/dialog/dialogService';
import { EmptyState } from '../design/emptyState/emptyState';
import { Icon } from '../design/icon/icon';
import { Skeleton } from '../design/skeleton/skeleton';

/**
 * The apps menu: the apps in rows of six in an 850 px column. Typing anywhere opens its search bar, which narrows the
 * apps and lists the menus whose path matches; the arrows move between the apps and Enter opens the one marked.
 * Phones always show the search bar.
 */
@Component({
  selector: 'crisol-app-launcher',
  imports: [AppTile, EmptyState, Icon, RouterLink, Skeleton, TranslocoPipe],
  templateUrl: './appLauncher.html',
  host: { class: 'block', '(document:keydown)': 'searchOnTyping($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppLauncher {
  private static readonly columns = 6;
  private static readonly shownMenus = 12;

  protected readonly menuStore = inject(MenuStore);
  private readonly viewport = inject(Viewport);
  private readonly dialogs = inject(DialogService);
  private readonly router = inject(Router);
  private readonly searchInput = viewChild<ElementRef<HTMLInputElement>>('searchInput');

  protected readonly query = signal('');
  protected readonly activeIndex = signal(-1);
  protected readonly searching = computed(() => this.query() !== '' || this.viewport.isPhone());
  protected readonly apps = computed(() =>
    this.menuStore.apps().filter((app) => SearchText.matchesSearch(app.name, this.query())),
  );
  /** Menus below an app whose path matches, when searching. */
  protected readonly menus = computed(() => {
    const query = this.query();
    if (query.trim() === '') {
      return [];
    }
    return this.menuStore
      .destinations()
      .filter((destination) => destination.path !== '')
      .filter((destination) => SearchText.matchesSearch(`${destination.path} ${destination.label}`, query))
      .slice(0, AppLauncher.shownMenus)
      .map((destination) => ({ url: destination.url, parts: [...destination.path.split(' / '), destination.label] }));
  });

  constructor() {
    effect(() => {
      this.searchInput()?.nativeElement.focus();
    });
  }

  protected type(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.query.set(event.target.value);
      this.activeIndex.set(event.target.value === '' ? -1 : 0);
    }
  }

  protected navigate(event: KeyboardEvent): void {
    const steps: Record<string, number> = {
      ArrowRight: 1,
      ArrowLeft: -1,
      ArrowDown: AppLauncher.columns,
      ArrowUp: -AppLauncher.columns,
    };
    const step = steps[event.key];
    const count = this.apps().length;
    if (step !== undefined && count > 0) {
      event.preventDefault();
      this.activeIndex.update((index) => Math.min(count - 1, Math.max(0, index + step)));
    } else if (event.key === 'Enter') {
      const app = this.apps()[Math.max(this.activeIndex(), 0)];
      if (app) {
        void this.router.navigateByUrl(this.menuStore.appUrl(app));
      }
    } else if (event.key === 'Escape') {
      this.query.set('');
      this.activeIndex.set(-1);
    }
  }

  protected searchOnTyping(event: KeyboardEvent): void {
    const typing = event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey;
    const editing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
    if (typing && !editing && event.key !== ' ' && !this.dialogs.anyOpen()) {
      event.preventDefault();
      this.query.update((query) => query + event.key);
      this.activeIndex.set(0);
    }
  }
}
