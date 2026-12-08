import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  computed,
  inject,
  input,
  output,
  signal,
  viewChild,
} from '@angular/core';
import { SearchInput } from '../../design/searchBox/searchInput';
import { SearchBox } from '../../design/searchBox/searchBox';
import { TranslocoPipe } from '@jsverse/transloco';
import type { ComboboxOption } from '../../design/combobox/comboboxItems';
import type { CollectionState } from './collectionState';
import { FacetChip } from './facetChip';
import type { Favorite } from '../../core/api/types/favorite';
import type { FavoriteChoice } from '../../core/api/types/favoriteChoice';
import type { SearchArch } from './searchArch';
import { SearchMenu } from './searchMenu';

/**
 * The search pill: facet chips, then free text that becomes a field search («Search Name for: …»). A click in it
 * opens the filters, groupings and favorites, centred under it.
 */
@Component({
  selector: 'crisol-search-bar',
  imports: [SearchInput, SearchBox, FacetChip, SearchMenu, TranslocoPipe],
  templateUrl: './searchBar.html',
  host: {
    class: 'relative block w-full',
    '(document:pointerdown)': 'closeOnOutsideClick($event)',
    '(keydown.escape)': 'closeAll()',
    '(click)': 'focusInput($event)',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchBar {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  readonly state = input.required<CollectionState>();
  readonly arch = input.required<SearchArch>();
  readonly groupableFields = input.required<ComboboxOption[]>();
  readonly favorites = input<Favorite[]>([]);
  /** The Favorites column of the panel; a dialog's search has none. */
  readonly favoritesShown = input(true);
  readonly favoriteSaved = output<FavoriteChoice>();
  readonly favoriteRemoved = output<number>();

  private readonly searchInput = viewChild.required<ElementRef<HTMLInputElement>>('searchInput');
  protected readonly menuOpen = signal(false);
  protected readonly text = signal('');
  protected readonly activeIndex = signal(0);
  protected readonly facets = computed(() => this.state().facets(this.arch()));
  protected readonly suggestions = computed(() => (this.text().trim() === '' ? [] : this.arch().fields));

  protected updateText(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.text.set(event.target.value);
      this.activeIndex.set(0);
      this.menuOpen.set(false);
    }
  }

  /** A click in the pill (not on a facet's ×) focuses the text and, without text, opens the panel. */
  protected focusInput(event: MouseEvent): void {
    const target = event.target;
    if (!(target instanceof Element) || !target.closest('[crisol-search-box]') || target.closest('button')) {
      return;
    }
    this.searchInput().nativeElement.focus();
    if (this.text() === '') {
      this.menuOpen.set(!this.menuOpen());
    }
  }

  protected onKeydown(event: KeyboardEvent): void {
    const count = this.suggestions().length;
    if (event.key === 'ArrowDown' && count > 0) {
      event.preventDefault();
      this.activeIndex.update((index) => (index + 1) % count);
    } else if (event.key === 'ArrowUp' && count > 0) {
      event.preventDefault();
      this.activeIndex.update((index) => (index - 1 + count) % count);
    } else if (event.key === 'Enter') {
      const field = this.suggestions()[this.activeIndex()];
      if (field) {
        this.addSearch(field.name, field.label);
      }
    } else if (event.key === 'Backspace' && this.text() === '') {
      this.state().removeLastFacet(this.arch());
    }
  }

  protected addSearch(fieldName: string, label: string): void {
    this.state().addFieldSearch({ fieldName, label, text: this.text().trim() });
    this.text.set('');
  }

  protected closeAll(): void {
    this.menuOpen.set(false);
    this.text.set('');
  }

  protected closeOnOutsideClick(event: PointerEvent): void {
    if (event.target instanceof Node && !this.host.nativeElement.contains(event.target)) {
      this.menuOpen.set(false);
    }
  }
}
