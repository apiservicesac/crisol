import { NgTemplateOutlet } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  inject,
  input,
  linkedSignal,
  type TemplateRef,
} from '@angular/core';
import { TabContent, TabList, TabPanel, Tabs } from '@angular/aria/tabs';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { Tab } from '../../../design/tabs/tab';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FormContext } from '../host/formContext';

@Component({
  selector: 'crisol-notebook-node',
  imports: [NgTemplateOutlet, Tab, TabContent, TabList, TabPanel, Tabs],
  template: `
    <div ngTabs>
      <div
        ngTabList
        class="-mx-6 mt-5.5 flex items-end overflow-x-auto [scrollbar-width:none] border-b border-line px-6 max-md:-mx-4 max-md:px-4"
        [(selectedTab)]="selectedPage"
      >
        @for (page of pages(); track page.key) {
          <crisol-tab appearance="boxed" [value]="page.key">{{ page.label }}</crisol-tab>
        }
      </div>
      @for (page of pages(); track page.key) {
        <div
          ngTabPanel
          class="-mx-6 min-h-37.5 px-6 pt-4 pb-5.5 inert:hidden max-md:-mx-4 max-md:px-4"
          [value]="page.key"
        >
          <ng-template ngTabContent>
            @for (child of page.children; track $index) {
              <ng-container *ngTemplateOutlet="childTemplate(); context: { $implicit: child, display: 'block' }" />
            }
          </ng-template>
        </div>
      }
    </div>
  `,
  host: { class: 'block clear-both' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NotebookNode {
  private readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();

  protected readonly pages = computed(() =>
    ArchElementReader.children(this.node())
      .filter(
        (page) =>
          page.tag === 'page' &&
          !ExpressionEvaluator.evaluateModifier(page.attrs['invisible'], this.form.state.values()),
      )
      .map((page, index) => ({
        key: page.attrs['name'] ?? String(index),
        label: page.attrs['string'] ?? '',
        children: ArchElementReader.children(page),
      })),
  );
  /** The page the user opened, kept while it stays visible (a value changing re-reads the pages); else the first. */
  protected readonly selectedPage = linkedSignal<{ key: string }[], string | undefined>({
    source: this.pages,
    computation: (pages, previous) =>
      previous && pages.some((page) => page.key === previous.value) ? previous.value : pages[0]?.key,
  });
}
