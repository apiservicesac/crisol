import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, TemplateRef, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import { Tooltip } from '../../design/tooltip/tooltip';
import { FormContext } from '../form/host/formContext';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { HighlightText } from './highlightText';
import { SettingsArchReader } from './settingsArchReader';
import { SettingsContext } from './settingsContext';

/**
 * `<setting string help documentation company_dependent>`: the checkbox of its boolean field on the left, then
 * its title, help and content; hidden while the search box finds nothing in it.
 */
@Component({
  selector: 'crisol-searchable-setting',
  imports: [Checkbox, HighlightText, Icon, NgTemplateOutlet, Tooltip, TranslocoPipe],
  template: `
    @if (visible()) {
      <div
        class="flex gap-3 border-l-2 border-line py-2 pl-4"
        [attr.id]="node().attrs['id']"
        [attr.title]="node().attrs['title']"
      >
        @if (header(); as field) {
          <crisol-checkbox
            class="mt-1"
            [inputId]="'setting-' + field.attrs['name']"
            [checked]="checked()"
            [disabled]="headerReadonly()"
            [label]="title()"
            (checkedChange)="toggle($event)"
          />
        }
        <div class="min-w-0 flex-1">
          @if (title()) {
            <div class="flex items-center gap-1.5">
              <label class="font-semibold" [attr.for]="header() ? 'setting-' + header()?.attrs['name'] : null">
                <crisol-highlight-text [text]="title()" />
              </label>
              @if (companyDependent()) {
                <crisol-icon
                  name="company"
                  [size]="14"
                  class="text-subtle"
                  [crisolTooltip]="'settings.companyDependent' | transloco"
                />
              }
              @if (documentation(); as url) {
                <a
                  class="text-subtle hover:text-accent"
                  target="_blank"
                  rel="noopener noreferrer"
                  [href]="url"
                  [attr.aria-label]="'settings.documentation' | transloco"
                >
                  <crisol-icon name="help" [size]="14" />
                </a>
              }
            </div>
          }
          @if (node().attrs['help']; as help) {
            <p class="mt-0.5 text-md text-muted"><crisol-highlight-text [text]="help" /></p>
          }
          <div class="mt-1.5">
            @for (child of body(); track $index) {
              <ng-container *ngTemplateOutlet="childTemplate(); context: { $implicit: child }" />
            }
          </div>
        </div>
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchableSetting {
  private readonly form = inject(FormContext);
  private readonly context = inject(SettingsContext);
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();
  /** Shown whatever the search, because its block matched by title. */
  readonly revealed = input(false);

  protected readonly header = computed(() => SettingsArchReader.headerField(this.node(), this.form.fields()));
  protected readonly title = computed(() => {
    const header = this.header();
    const label = header ? this.form.fields()[header.attrs['name'] ?? '']?.string : undefined;
    return this.node().attrs['string'] ?? label ?? '';
  });
  protected readonly body = computed(() =>
    ArchElementReader.children(this.node()).filter((child) => child !== this.header()),
  );
  protected readonly checked = computed(() => this.form.state.values()[this.header()?.attrs['name'] ?? ''] === true);
  protected readonly headerReadonly = computed(() => {
    const header = this.header();
    const field = header ? this.form.fields()[header.attrs['name'] ?? ''] : undefined;
    return (
      Boolean(field?.readonly) ||
      ExpressionEvaluator.evaluateModifier(header?.attrs['readonly'], this.form.state.values())
    );
  });
  protected readonly companyDependent = computed(() => new ArchElementReader(this.node()).isTrue('company_dependent'));
  protected readonly documentation = computed(() => {
    const url = this.node().attrs['documentation'] ?? '';
    return /^https?:\/\//.test(url) ? url : null;
  });
  protected readonly visible = computed(
    () =>
      !ExpressionEvaluator.evaluateModifier(this.node().attrs['invisible'], this.form.state.values()) &&
      (this.revealed() || SettingsArchReader.settingMatches(this.node(), this.form.fields(), this.context.query())),
  );

  /** The header checkbox; the server's onchange runs when one watches it (Enforce two-factor authentication). */
  protected toggle(checked: boolean): void {
    const name = this.header()?.attrs['name'];
    if (name) {
      this.form.state.setValue(name, checked);
      void this.form.fieldChanged(name);
    }
  }
}
