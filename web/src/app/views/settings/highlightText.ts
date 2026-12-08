import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { SearchText } from '../../core/format/searchText';
import { SettingsContext } from './settingsContext';

interface TextPart {
  text: string;
  match: boolean;
}

/** A text of the settings with the parts matching the search box marked, ignoring case and accents. */
@Component({
  selector: 'crisol-highlight-text',
  template: `@for (part of parts(); track $index) {
    @if (part.match) {
      <mark class="rounded-xs bg-warning-soft text-ink">{{ part.text }}</mark>
    } @else {
      <span>{{ part.text }}</span>
    }
  }`,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HighlightText {
  private readonly context = inject(SettingsContext);
  readonly text = input.required<string>();

  protected readonly parts = computed<TextPart[]>(() => {
    const text = this.text();
    const query = SearchText.normalizeSearchText(this.context.query());
    if (query === '') {
      return [{ text, match: false }];
    }
    // One folded character per original one, so positions found in the folded text cut the original.
    const folded = text
      .split('')
      .map((character) => SearchText.normalizeSearchText(character).charAt(0) || character)
      .join('');
    const parts: TextPart[] = [];
    let start = 0;
    for (let found = folded.indexOf(query); found >= 0; found = folded.indexOf(query, start)) {
      parts.push(
        { text: text.slice(start, found), match: false },
        { text: text.slice(found, found + query.length), match: true },
      );
      start = found + query.length;
    }
    parts.push({ text: text.slice(start), match: false });
    return parts.filter((part) => part.text !== '');
  });
}
