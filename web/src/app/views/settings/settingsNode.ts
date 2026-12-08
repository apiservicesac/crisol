import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { AddonOutlet } from '../shared/addonOutlet';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { InstalledAddons } from '../../core/registry/installedAddons';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchNode } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { FormContext } from '../form/host/formContext';
import { FieldNode } from '../form/nodes/fieldNode';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { HighlightText } from './highlightText';
import { SearchableSetting } from './searchableSetting';
import { SettingsBlock } from './settingsBlock';

/**
 * Renders one node of a settings app and recurses: blocks, settings, fields (read-only ones as text, like the
 * counts of General Settings) with their `<label for>`, action and object buttons, the settings widgets, and plain
 * markup whose texts the search highlights.
 */
@Component({
  selector: 'crisol-settings-node',
  imports: [AddonOutlet, Button, FieldNode, HighlightText, Icon, SearchableSetting, SettingsBlock],
  template: `
    @if (element(); as current) {
      @if (!invisible()) {
        @switch (current.tag) {
          @case ('block') {
            <crisol-settings-block [node]="current" [childTemplate]="childTemplate" />
          }
          @case ('setting') {
            <crisol-searchable-setting [node]="current" [childTemplate]="childTemplate" [revealed]="revealed()" />
          }
          @case ('field') {
            @if (!isReadonly()) {
              <crisol-field-node [node]="current" />
            } @else if (readonlyText(); as text) {
              <span class="whitespace-pre-line" [class]="textClasses()">{{ text }}</span>
            }
          }
          @case ('button') {
            @if (isLink()) {
              <button
                type="button"
                class="inline-flex items-center gap-1.5 font-medium text-accent hover:underline disabled:opacity-50"
                [disabled]="form.busy()"
                (click)="run()"
              >
                <crisol-icon name="arrowRight" [size]="15" /><crisol-highlight-text [text]="label()" />
              </button>
            } @else {
              <button crisol-button type="button" [disabled]="form.busy()" (click)="run()">
                <crisol-highlight-text [text]="label()" />
              </button>
            }
          }
          @case ('widget') {
            @if (settingsWidget(); as widget) {
              <crisol-addon-outlet [definition]="widget" />
            }
          }
          @case ('label') {
            <label class="block pt-1 text-sm text-muted" [attr.for]="labelFor()">
              <crisol-highlight-text [text]="labelText()" />
            </label>
          }
          @case ('br') {
            <br />
          }
          @case ('span') {
            <span class="mx-1">
              @for (child of current.children; track $index) {
                <crisol-settings-node [node]="child" />
              }
            </span>
          }
          @default {
            <div [class]="current.tag === 'div' ? 'block' : 'contents'">
              @for (child of current.children; track $index) {
                <crisol-settings-node [node]="child" [revealed]="revealed()" />
              }
            </div>
          }
        }
      }
    } @else if (text().trim()) {
      <crisol-highlight-text [text]="text()" />
    }

    <ng-template #childTemplate let-element let-revealed="revealed">
      <crisol-settings-node [node]="element" [revealed]="revealed ?? false" />
    </ng-template>
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsNode {
  protected readonly form = inject(FormContext);
  private readonly runner = inject(ArchButtonRunner);
  private readonly addons = inject(InstalledAddons);
  private readonly settingsWidgets = (inject(RegistryTokens.settingsWidgets, { optional: true }) ?? []).flat();
  private readonly host = inject(ArchButtonHost);
  private readonly formatter = inject(FieldFormatter);
  readonly node = input.required<ArchNode>();
  /** Inside a block found by its title: its settings show whatever the search. */
  readonly revealed = input(false);

  protected readonly element = computed(() => {
    const node = this.node();
    return ArchElementReader.isElement(node) ? node : null;
  });
  protected readonly text = computed(() => {
    const node = this.node();
    return ArchElementReader.isElement(node) ? '' : node.text;
  });
  protected readonly invisible = computed(() =>
    ExpressionEvaluator.evaluateModifier(this.element()?.attrs['invisible'], this.form.state.values()),
  );
  private readonly field = computed(() => this.form.fields()[this.element()?.attrs['name'] ?? '']);
  protected readonly isReadonly = computed(() => Boolean(this.field()?.readonly));
  /** Read-only fields show their value as text; empty ones show nothing. */
  protected readonly readonlyText = computed(() => {
    const field = this.field();
    if (!field?.readonly) {
      return null;
    }
    const element = this.element();
    if (!element) {
      return null;
    }
    const values = this.form.state.values();
    return (
      this.formatter.format(values[element.attrs['name'] ?? ''], FieldPresentation.of(element, field), values) || null
    );
  });
  /** Odoo's `fw-bold` and `text-muted` on read-only fields. */
  protected readonly textClasses = computed(() => {
    const element = this.element();
    const reader = element ? new ArchElementReader(element) : null;
    return [reader?.hasClass('fw-bold') ? 'font-semibold' : '', reader?.hasClass('text-muted') ? 'text-muted' : '']
      .filter(Boolean)
      .join(' ');
  });
  /** The settings widget the arch names (`<widget name="res_config_dev_tool"/>`), when its module is installed. */
  protected readonly settingsWidget = computed(() => {
    const name = this.element()?.attrs['name'];
    return this.addons.filter(this.settingsWidgets).findLast((definition) => definition.name === name) ?? null;
  });
  protected readonly label = computed(() => this.element()?.attrs['string'] ?? this.element()?.attrs['name'] ?? '');
  /** `<label for="field"/>`: its `string`, else the field's label, as Odoo's settings rows. */
  protected readonly labelText = computed(() => {
    const element = this.element();
    return element?.attrs['string'] ?? this.form.fields()[element?.attrs['for'] ?? '']?.string ?? '';
  });
  protected readonly labelFor = computed(() => `${this.form.idPrefix()}${this.element()?.attrs['for'] ?? ''}`);
  protected readonly isLink = computed(() => {
    const element = this.element();
    const reader = element ? new ArchElementReader(element) : null;
    return reader !== null && (reader.hasClass('btn-link') || reader.hasClass('oe_link'));
  });

  /** A button of the settings, run by `ArchButtonRunner`: it opens the action it names or its method answers. */
  protected run(): void {
    const element = this.element();
    if (element) {
      void this.runner.run(element, this.form.state.values(), this.host);
    }
  }
}
