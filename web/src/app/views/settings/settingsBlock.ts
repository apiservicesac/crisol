import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, TemplateRef, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../core/api/types/viewArch';
import { SearchText } from '../../core/format/searchText';
import { FormContext } from '../form/host/formContext';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { HighlightText } from './highlightText';
import { SettingsArchReader } from './settingsArchReader';
import { SettingsContext } from './settingsContext';

/** `<block title help>`: a titled group of settings in two columns, hidden while the search finds nothing in it. */
@Component({
  selector: 'crisol-settings-block',
  imports: [HighlightText, NgTemplateOutlet],
  template: `
    @if (visible()) {
      @if (node().attrs['title']; as title) {
        <h2 class="border-b border-line bg-sunken px-4 py-2.25 text-lg font-semibold md:px-8">
          <crisol-highlight-text [text]="title" />
        </h2>
      }
      @if (node().attrs['help']; as help) {
        <p class="px-4 pt-3 text-muted md:px-8"><crisol-highlight-text [text]="help" /></p>
      }
      <div class="grid gap-x-12 gap-y-1 px-4 pt-3.5 pb-4 md:grid-cols-2 md:px-8 md:pt-5 md:pb-6.5">
        @for (child of children(); track $index) {
          <ng-container *ngTemplateOutlet="childTemplate(); context: { $implicit: child, revealed: titleMatches() }" />
        }
      </div>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsBlock {
  private readonly form = inject(FormContext);
  private readonly context = inject(SettingsContext);
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();

  protected readonly children = computed(() => ArchElementReader.children(this.node()));
  protected readonly visible = computed(() =>
    SettingsArchReader.blockMatches(this.node(), this.form.fields(), this.context.query()),
  );
  /** A block found by its title shows all its settings. */
  protected readonly titleMatches = computed(() =>
    SearchText.matchesSearch(this.node().attrs['title'] ?? '', this.context.query()),
  );
}
