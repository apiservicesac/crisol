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
        <h2
          class="-mt-px flex h-10.5 items-center border-y border-line bg-sunken px-6 text-lg font-medium tracking-[-0.01em]"
        >
          <crisol-highlight-text [text]="title" />
        </h2>
      }
      @if (node().attrs['help']; as help) {
        <p class="px-8 pt-4 text-sm text-muted"><crisol-highlight-text [text]="help" /></p>
      }
      <div class="grid gap-x-8 gap-y-7 px-8 pt-6 pb-7 max-md:px-4 md:grid-cols-2">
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
